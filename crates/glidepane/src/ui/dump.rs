//! Scene dump: the element tree of a screen as JSON, with
//! layout boxes, resolved property values and what each binding reads, so a
//! person or an agent can check a screen without looking at it.

use super::value::{Read, Scope, eval, item_of};
use super::{El, Ui, Value, frame_of};
use crate::core::kurbo::Shape;
use glidepane_lang::ast::{Expr, ExprKind};
use glidepane_lang::error::json_str;
use std::collections::HashMap;
use std::fmt::Write;

/// Names a binding can read besides declarations and repeat variables.
const BUILTIN_READS: &[&str] = &["pressed", "hovered", "focused", "parent", "root", "w", "h", "x", "y"];

fn num(v: f64) -> String {
    if !v.is_finite() {
        return "null".into();
    }
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() && r.abs() < 1e15 { format!("{}", r as i64) } else { format!("{r}") }
}

fn color(c: crate::core::Color) -> String {
    if c.a == 255 {
        format!("\"#{:02x}{:02x}{:02x}\"", c.r, c.g, c.b)
    } else {
        format!("\"#{:02x}{:02x}{:02x}{:02x}\"", c.r, c.g, c.b, c.a)
    }
}

fn list<T>(items: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String {
    format!("[{}]", items.into_iter().map(f).collect::<Vec<_>>().join(","))
}

/// A value as JSON. Colours are `#rrggbb[aa]`, boxes `[x,y,w,h]`, paths their
/// bounding box.
pub fn value_json(v: &Value, r: &dyn Read) -> String {
    match v {
        Value::None => "null".into(),
        Value::Num(n) => num(*n),
        Value::Bool(b) => b.to_string(),
        Value::Str(s) | Value::Word(s) => json_str(s),
        Value::Color(c) => color(*c),
        Value::Linear(a, cs) => format!("{{\"linear\":{},\"colors\":{}}}", num(*a), list(cs, |c| color(*c))),
        Value::Point(x, y) => format!("[{},{}]", num(*x), num(*y)),
        Value::Path(p) => {
            let b = p.bounding_box();
            format!("{{\"path\":[{},{},{},{}]}}", num(b.x0), num(b.y0), num(b.width()), num(b.height()))
        }
        Value::List(l) => list(l.iter(), |x| value_json(x, r)),
        Value::Frame(f) => list(f.iter(), |x| num(*x)),
        Value::Record(fs) => {
            format!(
                "{{{}}}",
                fs.iter().map(|(k, x)| format!("{}:{}", json_str(k), value_json(x, r))).collect::<Vec<_>>().join(",")
            )
        }
        Value::Item(it) => value_json(&item_of(&eval(&it.over, &it.scope, r), it.i), r),
    }
}

/// What expression `e` reads: declarations, repeat variables, `$tokens`.
fn reads(e: &Expr, sc: &Scope, out: &mut Vec<String>) {
    e.walk(&mut |x| {
        let n = match &x.kind {
            ExprKind::Token(t) => format!("${t}"),
            ExprKind::Name(n)
                if sc.locals.iter().any(|(l, _)| l == n)
                    || sc.env.decls.contains_key(n)
                    || sc.env.params.contains_key(n)
                    || sc.env.defaults.contains_key(n)
                    || BUILTIN_READS.contains(&n.as_str()) =>
            {
                n.clone()
            }
            _ => return,
        };
        if !out.contains(&n) {
            out.push(n);
        }
    });
}

pub(super) fn kind(el: El) -> &'static str {
    match el {
        El::Group => "group",
        El::Rect => "rect",
        El::Text => "text",
        El::Field => "field",
        El::Path => "path",
        El::Image => "image",
        El::Row => "row",
        El::Column => "column",
        El::Grid => "grid",
        El::Scroll => "scroll",
    }
}

impl Ui {
    /// The screens of the loaded files, in file order.
    pub fn screen_names(&self) -> Vec<String> {
        self.files.iter().flat_map(|f| f.screens.iter()).map(|s| s.name.text.clone()).collect()
    }

    /// A declared value of the current screen as JSON (see [`Ui::get`]).
    pub fn get_json(&self, name: &str) -> Option<String> {
        self.get(name).map(|v| value_json(&v, &self.store))
    }

    /// The declarations of the current screen and their values, as a JSON object.
    pub fn values_json(&self) -> String {
        let Some(sc) = self.screens.get(self.current) else { return "{}".into() };
        let mut values: Vec<_> = sc.env.decls.iter().collect();
        values.sort_by(|a, b| a.0.cmp(b.0));
        let st = &self.store;
        let items: Vec<String> =
            values.iter().map(|(k, s)| format!("{}:{}", json_str(k), value_json(&st.get(**s).clone(), st))).collect();
        format!("{{{}}}", items.join(","))
    }

    /// The current screen as JSON (see [`Ui::dump_screen`]).
    pub fn dump(&self) -> String {
        self.dump_screen(self.current_screen()).unwrap_or_else(|| "null".into())
    }

    /// Screen `name` (built before) as JSON: `screen`, `size`, `theme`,
    /// `values` (its declarations), `elements` (tree: `kind`, `component`,
    /// `box` [x, y, w, h] from the layout, `text`, `props` resolved, `reads`
    /// per property that is a binding, `input` for elements that take input,
    /// `children`) and `hidden` (elements left out: a false `if`, an unused
    /// repeat slot). Call after `frame`.
    pub fn dump_screen(&self, name: &str) -> Option<String> {
        let si = self.screens.iter().position(|s| s.name == name)?;
        let st = &self.store;
        let r: &dyn Read = st;
        let sc = &self.screens[si];
        let mut values: Vec<_> = sc.env.decls.iter().collect();
        values.sort_by(|a, b| a.0.cmp(b.0));
        // children of each layout node
        let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, l) in self.lbinds.iter().enumerate() {
            kids.entry(l.parent).or_default().push(i);
        }
        let mut hidden = 0;
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"screen\":{},\"size\":[{},{}],\"theme\":{},\"strings\":{},\"values\":{{{}}},\"elements\":",
            json_str(name),
            self.size.0,
            self.size.1,
            self.theme().map_or("null".into(), json_str),
            self.strings().map_or("null".into(), json_str),
            values
                .iter()
                .map(|(k, s)| format!("{}:{}", json_str(k), value_json(&st.get(**s).clone(), r)))
                .collect::<Vec<_>>()
                .join(",")
        );
        self.dump_children(sc.root, &kids, &mut hidden, &mut out);
        let _ = write!(out, ",\"hidden\":{hidden}}}");
        Some(out)
    }

    fn dump_children(&self, node: usize, kids: &HashMap<usize, Vec<usize>>, hidden: &mut usize, out: &mut String) {
        out.push('[');
        let mut first = true;
        for &i in kids.get(&node).map(Vec::as_slice).unwrap_or(&[]) {
            let l = &self.lbinds[i];
            if l.gone {
                *hidden += 1 + self.count_below(l.node, kids);
                continue;
            }
            if !first {
                out.push(',');
            }
            first = false;
            self.dump_element(i, kids, hidden, out);
        }
        out.push(']');
    }

    fn count_below(&self, node: usize, kids: &HashMap<usize, Vec<usize>>) -> usize {
        kids.get(&node).map_or(0, |k| k.iter().map(|&i| 1 + self.count_below(self.lbinds[i].node, kids)).sum())
    }

    fn dump_element(&self, i: usize, kids: &HashMap<usize, Vec<usize>>, hidden: &mut usize, out: &mut String) {
        let st = &self.store;
        let r: &dyn Read = st;
        let l = &self.lbinds[i];
        let f = frame_of(st.get(l.frame));
        let _ = write!(
            out,
            "{{\"id\":{i},\"kind\":\"{}\",\"box\":[{},{},{},{}]",
            kind(l.el),
            num(f.x0),
            num(f.y0),
            num(f.width()),
            num(f.height())
        );
        if let Some(c) = &l.comp {
            let _ = write!(out, ",\"component\":{}", json_str(c));
            // its parameters: given by the caller, else the default
            if let Some((_, sc)) = l.props.list.first() {
                let env = &sc.env;
                let mut ps: Vec<(&String, String)> = env
                    .defaults
                    .iter()
                    .filter(|(k, _)| !env.params.contains_key(*k))
                    .map(|(k, e)| (k, value_json(&eval(e, sc, r), r)))
                    .collect();
                ps.extend(env.params.iter().map(|(k, (e, csc))| (k, value_json(&eval(e, csc, r), r))));
                ps.sort();
                let ps: Vec<String> = ps.iter().map(|(k, v)| format!("{}:{v}", json_str(k))).collect();
                let _ = write!(out, ",\"params\":{{{}}}", ps.join(","));
            }
        }
        if let Some((e, sc)) = &l.arg {
            let mut t = eval(e, sc, r).text();
            // as drawn: a secret field's text is dots
            if l.el == El::Field && super::is_secret(&l.props, r) {
                t = super::mask(&t);
            }
            let _ = write!(out, ",\"text\":{}", json_str(&t));
        }
        // properties: the last written wins (a caller's over the component's)
        let mut names: Vec<&str> = vec![];
        for (p, _) in l.props.list.iter().rev() {
            if !names.contains(&p.name.text.as_str()) {
                names.push(&p.name.text);
            }
        }
        names.reverse();
        let mut props = vec![];
        let mut binds = vec![];
        for n in &names {
            let vals = l.props.values(n, r).unwrap_or_default();
            let v = if vals.len() == 1 { value_json(&vals[0], r) } else { list(vals.iter(), |x| value_json(x, r)) };
            props.push(format!("{}:{v}", json_str(n)));
            if let Some((p, sc)) = l.props.get(n) {
                let mut rd = vec![];
                for e in &p.values {
                    reads(e, sc, &mut rd);
                }
                if !rd.is_empty() {
                    binds.push(format!("{}:{}", json_str(n), list(rd.iter(), |s| json_str(s))));
                }
            }
        }
        let _ = write!(out, ",\"props\":{{{}}}", props.join(","));
        if !binds.is_empty() {
            let _ = write!(out, ",\"reads\":{{{}}}", binds.join(","));
        }
        if let Some(ti) = self.targets.iter().position(|t| t.frame.id() == l.frame.id()) {
            let t = &self.targets[ti];
            let focusable = t.focusable.as_ref().is_some_and(|(e, sc)| eval(e, sc, r).truthy());
            let _ = write!(
                out,
                ",\"input\":{{\"handlers\":{},\"focusable\":{focusable},\"focused\":{},\"hovered\":{},\"pressed\":{}}}",
                list(t.handlers.iter(), |h| json_str(&h.0)),
                self.focus == Some(ti),
                self.hover == Some(ti),
                self.press == Some(ti)
            );
        }
        out.push_str(",\"children\":");
        self.dump_children(l.node, kids, hidden, out);
        out.push('}');
    }
}
