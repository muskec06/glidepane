//! Checks after parsing: names, properties, scopes, events, rules of
//! docs/ui-language-v0.md §3–§7. Collects all errors.

use crate::ast::*;
use crate::error::{Error, Kind, Source, Span, suggest};
use crate::schema;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What a component looks like from the outside.
pub struct ComponentSig {
    pub params: Vec<String>,
    pub base: String,
    /// Events the component declares: its users handle them with `on name`.
    pub events: Vec<String>,
}

pub struct Ctx<'a> {
    pub components: &'a HashMap<String, ComponentSig>,
    pub tokens: &'a HashSet<String>,
    pub errors: Vec<Error>,
}

/// The declaration (component or screen) a block belongs to.
struct Owner {
    names: HashSet<String>,
    writable: HashSet<String>,
    readonly: HashSet<String>,
    events: HashSet<String>,
    /// `in` and `out` names: set from outside, never animated.
    io: HashSet<String>,
}

/// Where a block sits.
#[derive(Clone, Copy, PartialEq)]
enum Place<'b> {
    /// Top level of a component (its base element) or screen.
    Root(&'b str),
    /// Inside an element.
    Element(&'b str),
    /// An instance of a component.
    Instance(&'b str),
    /// Inside repeat / if: children only.
    Control,
}

impl Ctx<'_> {
    fn err(&mut self, kind: Kind, src: &Arc<Source>, span: Span, msg: impl Into<String>) -> &mut Error {
        self.errors.push(Error::new(kind, src, span, msg));
        self.errors.last_mut().expect("pushed")
    }

    fn unknown<'c>(
        &mut self,
        src: &Arc<Source>,
        span: Span,
        what: &str,
        word: &str,
        candidates: impl IntoIterator<Item = &'c str> + Clone,
    ) {
        let hint = match suggest(word, candidates.clone()) {
            Some(s) => format!("did you mean `{s}`?"),
            None => {
                let all: Vec<&str> = candidates.into_iter().collect();
                if all.is_empty() || all.len() > 24 { String::new() } else { format!("one of: {}", all.join(", ")) }
            }
        };
        let msg = if what.contains("{}") {
            format!("unknown {}", what.replace("{}", &format!("`{word}`")))
        } else {
            format!("unknown {what} `{word}`")
        };
        let e = self.err(Kind::Unknown, src, span, msg);
        if !hint.is_empty() {
            e.hint = Some(hint);
        }
    }

    pub fn component(&mut self, src: &Arc<Source>, c: &Component) {
        let mut owner = Owner::new();
        for p in &c.params {
            if !owner.names.insert(p.name.text.clone()) {
                self.err(Kind::Duplicate, src, p.name.span, format!("parameter `{}` defined twice", p.name.text));
            }
            owner.readonly.insert(p.name.text.clone());
            if let Some(d) = &p.default {
                self.expr(src, d, &owner, &[]);
            }
        }
        self.declarations(src, &c.body, &mut owner);
        self.block(src, &c.body, Place::Root(&c.base.text), None, &owner, &mut vec![]);
    }

    pub fn screen(&mut self, src: &Arc<Source>, s: &Screen) {
        let mut owner = Owner::new();
        self.declarations(src, &s.body, &mut owner);
        if !s.body.items.iter().any(|i| matches!(i, Item::Property(p) if p.name.text == "size")) {
            self.err(Kind::Rule, src, s.name.span, format!("screen `{}` has no `size`", s.name.text)).hint =
                Some("add `size: 800, 480`".into());
        }
        self.block(src, &s.body, Place::Root("screen"), None, &owner, &mut vec![]);
    }

    fn declarations(&mut self, src: &Arc<Source>, body: &Block, owner: &mut Owner) {
        for item in &body.items {
            match item {
                Item::Decl { kind, name, .. } => {
                    if !owner.names.insert(name.text.clone()) {
                        self.err(Kind::Duplicate, src, name.span, format!("`{}` declared twice", name.text));
                    }
                    if *kind != DeclKind::Prop {
                        owner.io.insert(name.text.clone());
                    }
                    if *kind == DeclKind::In {
                        owner.readonly.insert(name.text.clone());
                    } else {
                        owner.writable.insert(name.text.clone());
                    }
                }
                Item::Events(names) => {
                    for n in names {
                        if !owner.events.insert(n.text.clone()) {
                            self.err(Kind::Duplicate, src, n.span, format!("event `{}` declared twice", n.text));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Properties valid in a place, for checks and hints.
    fn props_of(&self, place: Place) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = schema::COMMON.iter().map(|p| p.0).collect();
        let element = match place {
            Place::Root("screen") => {
                out.extend(schema::SCREEN.iter().map(|p| p.0));
                return out;
            }
            Place::Root(e) | Place::Element(e) => e,
            Place::Instance(c) => match self.components.get(c) {
                Some(sig) => {
                    let base = sig.base.clone();
                    return match schema::element_props(&base) {
                        Some(p) => p.map(|p| p.0).collect(),
                        None => out,
                    };
                }
                None => return out,
            },
            Place::Control => return vec![],
        };
        schema::element_props(element).map(|p| p.map(|p| p.0).collect()).unwrap_or(out)
    }

    fn block(
        &mut self,
        src: &Arc<Source>,
        block: &Block,
        place: Place,
        parent_element: Option<&str>,
        owner: &Owner,
        scope: &mut Vec<String>,
    ) {
        let props = self.props_of(place);
        let params: Vec<String> = match place {
            Place::Instance(c) => self.components.get(c).map(|s| s.params.clone()).unwrap_or_default(),
            _ => vec![],
        };
        let mut seen = HashSet::new();
        for item in &block.items {
            match item {
                Item::Decl { name, default, .. } => {
                    if !matches!(place, Place::Root(_)) {
                        self.err(Kind::Rule, src, name.span, "declarations belong at the top of a component or screen");
                    }
                    if let Some(d) = default {
                        self.expr(src, d, owner, scope);
                    }
                }
                Item::Events(names) => {
                    if !matches!(place, Place::Root(_)) {
                        self.err(Kind::Rule, src, names[0].span, "`event` belongs at the top of a component or screen");
                    }
                }
                Item::Animate { prop, timing } => {
                    if place == Place::Control {
                        self.err(Kind::Rule, src, prop.span, "`animate` cannot be used directly inside repeat or if");
                    } else if owner.io.contains(&prop.text) {
                        self.err(
                            Kind::Rule,
                            src,
                            prop.span,
                            format!("`{}` is an `in`/`out` value: animate a `prop` instead", prop.text),
                        )
                        .hint = Some(format!("prop shown: number = {}\nanimate shown: 200ms", prop.text));
                    } else if !owner.names.contains(&prop.text)
                        && !props.contains(&prop.text.as_str())
                        && !params.contains(&prop.text)
                    {
                        let cands: Vec<&str> =
                            owner.names.iter().map(String::as_str).chain(props.iter().copied()).collect();
                        self.unknown(src, prop.span, "property to animate", &prop.text, cands);
                    }
                    self.timing(src, timing, owner, scope);
                }
                Item::Handler { event, body } => {
                    if place == Place::Control {
                        self.err(Kind::Rule, src, event.span, "handlers cannot be used directly inside repeat or if");
                    }
                    // a field's text changed (`event.value`) or Enter was pressed;
                    // scrolled: `event.value` (offset), `event.max`
                    let builtin = |e: &str| -> Vec<String> {
                        match e {
                            "field" => vec!["change".into(), "submit".into()],
                            "scroll" => vec!["change".into()],
                            _ => vec![],
                        }
                    };
                    let own: Vec<String> = match place {
                        // a component's own events, and those of the element it is based on
                        Place::Instance(c) => self
                            .components
                            .get(c)
                            .map(|s| s.events.iter().cloned().chain(builtin(&s.base)).collect())
                            .unwrap_or_default(),
                        Place::Root(e) | Place::Element(e) => builtin(e),
                        Place::Control => vec![],
                    };
                    if !schema::EVENTS.contains(&event.text.as_str()) && !own.contains(&event.text) {
                        let cands = schema::EVENTS.iter().copied().chain(own.iter().map(String::as_str));
                        self.unknown(src, event.span, "event", &event.text, cands);
                    }
                    // `event` (x, y, value) is known inside handlers
                    scope.push("event".into());
                    for s in body {
                        self.stmt(src, s, owner, scope);
                    }
                    scope.pop();
                }
                Item::Property(p) => {
                    let n = p.name.text.as_str();
                    if place == Place::Control {
                        self.err(Kind::Rule, src, p.name.span, "repeat and if blocks hold elements only").hint =
                            Some("put the property on an element inside".into());
                    } else if !props.contains(&n) && !params.iter().any(|x| x == n) {
                        let cands: Vec<&str> = params.iter().map(String::as_str).chain(props.iter().copied()).collect();
                        let what = match place {
                            Place::Instance(c) => format!("property {{}} on `{c}`"),
                            Place::Root("screen") => "property {} on a screen".into(),
                            Place::Root(e) | Place::Element(e) => format!("property {{}} on `{e}`"),
                            Place::Control => "property".into(),
                        };
                        self.unknown(src, p.name.span, &what, n, cands);
                    } else if n == "at" && parent_element.is_some_and(|e| schema::LAYOUTS.contains(&e)) {
                        self.err(Kind::Rule, src, p.name.span, "`at` inside a row, column or grid").hint =
                            Some("the layout places its children; use gap, padding, align or grow".into());
                    }
                    if !seen.insert(n.to_string()) {
                        self.err(Kind::Duplicate, src, p.name.span, format!("property `{n}` set twice"));
                    }
                    for v in &p.values {
                        self.expr(src, v, owner, scope);
                    }
                }
                Item::Child(child) => {
                    let element_here = match place {
                        Place::Root("screen") => Some("screen"),
                        Place::Root(e) | Place::Element(e) => Some(e),
                        Place::Instance(_) => None,
                        Place::Control => parent_element,
                    };
                    if let Some(e) = element_here.filter(|e| matches!(*e, "text" | "field" | "path" | "image")) {
                        self.err(Kind::Rule, src, child_span(child), format!("`{e}` has no children"));
                        continue;
                    }
                    if let Place::Instance(c) = place {
                        self.err(
                            Kind::Rule,
                            src,
                            child_span(child),
                            format!("component `{c}` takes no children in v0"),
                        );
                        continue;
                    }
                    self.child(src, child, element_here, owner, scope);
                }
            }
        }
    }

    fn child(
        &mut self,
        src: &Arc<Source>,
        child: &Child,
        parent: Option<&str>,
        owner: &Owner,
        scope: &mut Vec<String>,
    ) {
        match child {
            Child::Element { name, arg, block } => {
                let n = name.text.as_str();
                if !schema::ELEMENTS.iter().any(|e| e.0 == n) {
                    let cands: Vec<&str> = schema::ELEMENTS.iter().map(|e| e.0).collect();
                    self.unknown(src, name.span, "element", n, cands);
                    return;
                }
                match (n, arg) {
                    ("text" | "field" | "image", None) => {
                        let what = match n {
                            "text" => "a string: text \"Hello\"",
                            "field" => "its text: field name { on change: name = event.value }",
                            _ => "a file: image \"logo.png\"",
                        };
                        self.err(Kind::Rule, src, name.span, format!("`{n}` needs {what}"));
                    }
                    ("text" | "field" | "image", Some(a)) => self.expr(src, a, owner, scope),
                    (_, Some(a)) => {
                        self.err(Kind::Rule, src, a.span, format!("`{n}` takes no argument")).hint =
                            Some("set properties inside { }".into());
                    }
                    _ => {}
                }
                self.block(src, block, Place::Element(n), parent, owner, scope);
            }
            Child::Instance { name, block } => {
                if !self.components.contains_key(&name.text) {
                    let cands: Vec<String> = self.components.keys().cloned().collect();
                    self.unknown(src, name.span, "component", &name.text, cands.iter().map(String::as_str));
                    return;
                }
                self.block(src, block, Place::Instance(&name.text), parent, owner, scope);
            }
            Child::Repeat { var, index, over, block, .. } => {
                self.expr(src, over, owner, scope);
                scope.push(var.text.clone());
                scope.extend(index.iter().map(|i| i.text.clone()));
                self.block(src, block, Place::Control, parent, owner, scope);
                scope.truncate(scope.len() - 1 - index.is_some() as usize);
            }
            Child::If { cond, block, .. } => {
                self.expr(src, cond, owner, scope);
                self.block(src, block, Place::Control, parent, owner, scope);
            }
        }
    }

    fn stmt(&mut self, src: &Arc<Source>, s: &Stmt, owner: &Owner, scope: &[String]) {
        match s {
            Stmt::Emit(n, value) => {
                if let Some(v) = value {
                    self.expr(src, v, owner, scope);
                }
                if !owner.events.contains(&n.text) {
                    let cands: Vec<&str> = owner.events.iter().map(String::as_str).collect();
                    self.unknown(src, n.span, "event", &n.text, cands);
                    if let Some(e) = self.errors.last_mut() {
                        e.hint.get_or_insert_with(|| format!("declare it: `event {}`", n.text));
                    }
                }
            }
            Stmt::Key(e) => self.expr(src, e, owner, scope),
            Stmt::Assign(n, e) => {
                if owner.readonly.contains(&n.text) {
                    self.err(Kind::Rule, src, n.span, format!("`{}` is set by the app or the caller", n.text)).hint =
                        Some("only `out` and `prop` can be assigned in a handler".into());
                } else if !owner.writable.contains(&n.text) {
                    let cands: Vec<&str> = owner.writable.iter().map(String::as_str).collect();
                    self.unknown(src, n.span, "property to assign", &n.text, cands);
                }
                self.expr(src, e, owner, scope);
            }
        }
    }

    fn timing(&mut self, src: &Arc<Source>, t: &Timing, owner: &Owner, scope: &[String]) {
        match t {
            Timing::Tween { duration, easing, delay } => {
                if let Some(d) = delay {
                    self.expr(src, d, owner, scope);
                }
                // a theme token (`$fast`) holds a duration too, and
                // so does a `duration` parameter
                if let ExprKind::Token(_) | ExprKind::Name(_) = duration.kind {
                    self.expr(src, duration, owner, scope);
                } else if !matches!(duration.kind, ExprKind::Number(_, crate::lexer::Unit::Ms | crate::lexer::Unit::S))
                {
                    self.err(Kind::Rule, src, duration.span, "a transition needs a duration").hint =
                        Some("e.g. `animate fill: 120ms` or `spring(snappy)`".into());
                }
                match easing {
                    Some(Easing::Named(n)) if !schema::EASINGS.contains(&n.text.as_str()) => {
                        self.unknown(src, n.span, "easing", &n.text, schema::EASINGS.iter().copied());
                    }
                    Some(Easing::Cubic(args, span)) if args.len() != 4 => {
                        self.err(Kind::Rule, src, *span, "cubic takes 4 numbers");
                    }
                    _ => {}
                }
            }
            Timing::Spring { args, span } => match args.as_slice() {
                [Expr { kind: ExprKind::Name(n), span }] => {
                    if !schema::SPRINGS.contains(&n.as_str()) {
                        self.unknown(src, *span, "spring", n, schema::SPRINGS.iter().copied());
                    }
                }
                [a, b] => {
                    self.expr(src, a, owner, scope);
                    self.expr(src, b, owner, scope);
                    let lit = |e: &Expr| match e.kind {
                        ExprKind::Number(v, _) => Some(v),
                        _ => None,
                    };
                    let bad = lit(a).is_some_and(|k| !(1.0..=1e6).contains(&k))
                        || lit(b).is_some_and(|c| !(0.0..=1e3).contains(&c));
                    if bad {
                        self.err(Kind::Rule, src, *span, "spring stiffness must be 1..1000000 and damping 0..1000")
                            .hint = Some("spring(300, 22)".into());
                    }
                }
                _ => {
                    self.err(Kind::Rule, src, *span, "spring takes a preset or (stiffness, damping)").hint =
                        Some("spring(snappy), spring(bouncy), spring(smooth) or spring(300, 22)".into());
                }
            },
        }
    }

    fn expr(&mut self, src: &Arc<Source>, e: &Expr, owner: &Owner, scope: &[String]) {
        let mut found: Vec<(Kind, Span, String, Option<String>)> = vec![];
        e.walk(&mut |x| match &x.kind {
            ExprKind::Name(n) => {
                let known = owner.names.contains(n)
                    || scope.contains(n)
                    || schema::BUILTIN_NAMES.contains(&n.as_str())
                    || schema::KEYWORDS.contains(&n.as_str())
                    || schema::EASINGS.contains(&n.as_str());
                if !known {
                    let cands = owner
                        .names
                        .iter()
                        .map(String::as_str)
                        .chain(scope.iter().map(String::as_str))
                        .chain(schema::BUILTIN_NAMES.iter().copied())
                        .chain(schema::KEYWORDS.iter().copied());
                    let hint = suggest(n, cands).map(|s| format!("did you mean `{s}`?"));
                    found.push((Kind::Unknown, x.span, format!("unknown name `{n}`"), hint));
                }
            }
            ExprKind::Token(t) => {
                if !self.tokens.contains(t) {
                    let hint =
                        suggest(t, self.tokens.iter().map(String::as_str)).map(|s| format!("did you mean `${s}`?"));
                    let hint =
                        hint.or_else(|| Some("define it in the theme, or in every strings table for a text".into()));
                    found.push((Kind::Unknown, x.span, format!("unknown token `${t}`"), hint));
                }
            }
            ExprKind::Call(n, args) => match schema::function(&n.text) {
                None => {
                    let hint = suggest(&n.text, schema::FUNCTIONS.iter().map(|f| f.0))
                        .map(|s| format!("did you mean `{s}`?"))
                        .or_else(|| Some("v0 has no user-defined functions".into()));
                    found.push((Kind::Unknown, n.span, format!("unknown function `{}`", n.text), hint));
                }
                Some((lo, hi)) if args.len() < lo || args.len() > hi => {
                    let want = if lo == hi { lo.to_string() } else { format!("{lo} to {hi}") };
                    found.push((
                        Kind::Rule,
                        x.span,
                        format!("`{}` takes {want} arguments, got {}", n.text, args.len()),
                        None,
                    ));
                }
                _ if n.text == "icon" => {
                    if let Some(name) = args.first().and_then(|a| a.plain_str())
                        && crate::icons::icon(name).is_none()
                    {
                        let hint = suggest(name, crate::icons::ICONS.iter().map(|i| i.0))
                            .map(|s| format!("did you mean `{s}`?"))
                            .or_else(|| Some("the built-in icons are listed in docs/guide/kit.md".into()));
                        found.push((Kind::Unknown, args[0].span, format!("unknown icon `{name}`"), hint));
                    }
                }
                _ => {}
            },
            _ => {}
        });
        for (kind, span, msg, hint) in found {
            self.err(kind, src, span, msg).hint = hint;
        }
    }
}

impl Owner {
    fn new() -> Self {
        Self {
            names: HashSet::new(),
            writable: HashSet::new(),
            readonly: HashSet::new(),
            events: HashSet::new(),
            io: HashSet::new(),
        }
    }
}

pub fn child_span(c: &Child) -> Span {
    match c {
        Child::Element { name, block, .. } | Child::Instance { name, block } => name.span.to(block.span),
        Child::Repeat { span, .. } | Child::If { span, .. } => *span,
    }
}
