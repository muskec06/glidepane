//! Lints (phase-2/06b): problems a person would see on the screen, found
//! without looking. They check the screen as it is now (call after `frame`);
//! elements out of the layout (a false `if`) are not checked.
//!
//! - `text-fit`: a text needs more room than its box.
//! - `contrast`: text against what is drawn below it is under WCAG 2 AA
//!   (4.5:1, or 3:1 for large text: 24 px, or 18.66 px bold). Disabled
//!   components are exempt, as in WCAG.
//! - `target-size`: an element that takes clicks, drags or keys is smaller
//!   than 24 x 24 px (WCAG 2.2 AA, 2.5.8).
//! - `off-screen`: an element's box is partly or fully outside the screen
//!   (not inside a `scroll` or a clipping group).
//! - `image`: an `image` element has no picture (a file that cannot be
//!   read or decoded, or an app image not set yet).
//! - `unused`: a component parameter or declaration, or a screen's `in` or
//!   `prop`, that nothing reads.

use super::value::{Read, eval};
use super::{El, Ui, Value, frame_of, text_style, token};
use crate::core::Color;
use crate::core::kurbo::{Point, Rect};
use glidepane_lang::ast::{Block, Child, DeclKind, Expr, ExprKind, Item, Stmt, Timing};
use glidepane_lang::error::json_str;
use glidepane_lang::{Source, Span};
use std::collections::HashMap;

/// Smallest target (WCAG 2.2 AA).
pub const MIN_TARGET: f64 = 24.0;

/// One finding.
#[derive(Clone, Debug)]
pub struct Lint {
    pub rule: &'static str,
    pub message: String,
    /// Element id (as in the scene dump) and its box.
    pub element: Option<usize>,
    pub at: Option<[f64; 4]>,
    /// `file:line:col` for `unused`.
    pub source: Option<String>,
}

/// Lints as a JSON array.
pub fn lints_json(lints: &[Lint]) -> String {
    let items: Vec<String> = lints
        .iter()
        .map(|l| {
            let mut s = format!("{{\"rule\":\"{}\",\"message\":{}", l.rule, json_str(&l.message));
            if let Some(e) = l.element {
                s += &format!(",\"element\":{e}");
            }
            if let Some(b) = l.at {
                s += &format!(",\"box\":[{},{},{},{}]", b[0], b[1], b[2], b[3]);
            }
            if let Some(src) = &l.source {
                s += &format!(",\"source\":{}", json_str(src));
            }
            s + "}"
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// Where an element sits: under a clip, in a disabled component, shown.
#[derive(Clone, Copy)]
struct Ctx {
    clipped: bool,
    disabled: bool,
    shown: bool,
}

fn rel_lum(c: Color) -> f64 {
    let f = |u: u8| {
        let x = u as f64 / 255.0;
        if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}

/// WCAG 2 contrast ratio of two opaque colours.
pub fn contrast(a: Color, b: Color) -> f64 {
    let (x, y) = (rel_lum(a), rel_lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `c` drawn over the opaque colour `below`.
fn over(below: Color, c: Color) -> Color {
    below.mix(c.with_alpha(255), c.a as f64 / 255.0)
}

fn solid(v: &Value) -> Option<Color> {
    match v {
        Value::Color(c) => Some(*c),
        Value::Linear(_, cs) if !cs.is_empty() => {
            let n = cs.len() as f64;
            let avg = |f: fn(&Color) -> u8| (cs.iter().map(|c| f(c) as f64).sum::<f64>() / n).round() as u8;
            Some(Color::rgba(avg(|c| c.r), avg(|c| c.g), avg(|c| c.b), avg(|c| c.a)))
        }
        _ => None,
    }
}

fn bx(f: Rect) -> [f64; 4] {
    let r = |v: f64| (v * 100.0).round() / 100.0;
    [r(f.x0), r(f.y0), r(f.width()), r(f.height())]
}

fn short(s: &str) -> String {
    let mut t: String = s.chars().take(32).collect();
    if s.chars().count() > 32 {
        t.push('…');
    }
    t
}

fn at(src: &Source, span: Span) -> String {
    let (l, c) = src.line_col(span.start);
    format!("{}:{l}:{c}", src.name)
}

/// Names read anywhere in a block (declarations and handler values, not
/// the names assigned to).
fn reads_in(block: &Block, out: &mut Vec<String>) {
    let expr = |e: &Expr, out: &mut Vec<String>| {
        e.walk(&mut |x| {
            if let ExprKind::Name(n) = &x.kind {
                out.push(n.clone());
            }
        })
    };
    for item in &block.items {
        match item {
            Item::Decl { default: Some(e), .. } => expr(e, out),
            Item::Animate { timing, .. } => match timing {
                Timing::Tween { duration, delay, .. } => {
                    expr(duration, out);
                    if let Some(d) = delay {
                        expr(d, out);
                    }
                }
                Timing::Spring { args, .. } => args.iter().for_each(|a| expr(a, out)),
            },
            Item::Handler { body, .. } => {
                for st in body {
                    match st {
                        Stmt::Emit(_, Some(e)) | Stmt::Assign(_, e) | Stmt::Key(e) => expr(e, out),
                        Stmt::Emit(_, None) => {}
                    }
                }
            }
            Item::Property(p) => p.values.iter().for_each(|e| expr(e, out)),
            Item::Child(c) => match c {
                Child::Element { arg, block, .. } => {
                    if let Some(a) = arg {
                        expr(a, out);
                    }
                    reads_in(block, out);
                }
                Child::Instance { block, .. } => reads_in(block, out),
                Child::Repeat { over, block, .. } => {
                    expr(over, out);
                    reads_in(block, out);
                }
                Child::If { cond, block, .. } => {
                    expr(cond, out);
                    reads_in(block, out);
                }
            },
            _ => {}
        }
    }
}

impl Ui {
    /// Lints of the current screen (see [`Ui::lint_screen`]).
    pub fn lint(&self) -> Vec<Lint> {
        self.lint_screen(self.current_screen()).unwrap_or_default()
    }

    /// Lints of screen `name` (built before) as it is now, then `unused`
    /// for all loaded files. None: no such screen.
    pub fn lint_screen(&self, name: &str) -> Option<Vec<Lint>> {
        let si = self.screens.iter().position(|s| s.name == name)?;
        let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, l) in self.lbinds.iter().enumerate() {
            kids.entry(l.parent).or_default().push(i);
        }
        let mut order = vec![];
        let top = Ctx { clipped: false, disabled: false, shown: true };
        self.lint_walk(self.screens[si].root, top, &kids, &mut order);
        // draw order: the overlay layer last
        let mut drawn: Vec<(usize, Ctx)> = order.iter().filter(|(i, _)| !self.lbinds[*i].overlay).copied().collect();
        drawn.extend(order.iter().filter(|(i, _)| self.lbinds[*i].overlay).copied());
        let mut out = vec![];
        for (pos, &(i, ctx)) in drawn.iter().enumerate() {
            if !ctx.shown {
                continue;
            }
            self.lint_text(i, ctx, &drawn[..pos], &mut out);
            self.lint_offscreen(i, ctx, &mut out);
            self.lint_image(i, &mut out);
        }
        self.lint_targets(si, &order, &mut out);
        self.lint_unused(&mut out);
        Some(out)
    }

    fn lint_walk(&self, node: usize, ctx: Ctx, kids: &HashMap<usize, Vec<usize>>, out: &mut Vec<(usize, Ctx)>) {
        let st = &self.store;
        let r: &dyn Read = st;
        for &i in kids.get(&node).map(Vec::as_slice).unwrap_or(&[]) {
            let l = &self.lbinds[i];
            if l.gone {
                continue;
            }
            let visible = l.props.one("visible", r).is_none_or(|v| v.truthy());
            let mut disabled = ctx.disabled;
            if l.comp.is_some()
                && let Some((_, sc)) = l.props.list.first()
            {
                let env = &sc.env;
                disabled |= match (env.params.get("disabled"), env.defaults.get("disabled")) {
                    (Some((e, csc)), _) => eval(e, csc, r).truthy(),
                    (None, Some(e)) => eval(e, sc, r).truthy(),
                    _ => false,
                };
            }
            let me = Ctx { clipped: ctx.clipped, disabled, shown: ctx.shown && visible };
            out.push((i, me));
            let clips = l.el == El::Scroll || l.el == El::Group && l.props.one("clip", r).is_some_and(|v| v.truthy());
            self.lint_walk(l.node, Ctx { clipped: ctx.clipped || clips, ..me }, kids, out);
        }
    }

    fn lint_text(&self, i: usize, ctx: Ctx, below: &[(usize, Ctx)], out: &mut Vec<Lint>) {
        let st = &self.store;
        let r: &dyn Read = st;
        let l = &self.lbinds[i];
        if l.el != El::Text {
            return;
        }
        let ts = text_style(&l.props, &l.arg, r);
        if ts.text.trim().is_empty() {
            return;
        }
        let f = frame_of(st.get(l.frame));
        let max_w = ts.wrap.then_some(f.width() as f32);
        let (tw, th, _) = self.fonts.borrow_mut().measure(&ts.text, max_w, ts.size, ts.weight, ts.lines);
        let (tw, th) = (tw as f64, th as f64);
        if tw > f.width() + 1.0 || th > f.height() + 1.0 {
            out.push(Lint {
                rule: "text-fit",
                message: format!(
                    "text \"{}\" needs {}x{} px, its box is {}x{}; make the box larger, set wrap: true, or shorten the text",
                    short(&ts.text),
                    tw.ceil(),
                    th.ceil(),
                    f.width().round(),
                    f.height().round()
                ),
                element: Some(i),
                at: Some(bx(f)),
                source: None,
            });
        }
        if ctx.disabled {
            return;
        }
        // what is drawn below the middle of the text
        let c = f.center();
        let mut bg = self.scene.background.with_alpha(255);
        for &(j, jc) in below {
            let b = &self.lbinds[j];
            if !jc.shown || b.el != El::Rect || !frame_of(st.get(b.frame)).contains(Point::new(c.x, c.y)) {
                continue;
            }
            if let Some(fill) = b.props.one("fill", r).as_ref().and_then(solid) {
                bg = over(bg, fill);
            }
        }
        let color = l.props.one("color", r).and_then(|v| v.color()).or_else(|| token(&l.props, "text", r));
        let Some(color) = color else { return };
        let fg = over(bg, color);
        let ratio = contrast(fg, bg);
        let large = ts.size >= 24.0 || ts.size >= 18.66 && ts.weight >= 700.0;
        let need = if large { 3.0 } else { 4.5 };
        if ratio < need {
            out.push(Lint {
                rule: "contrast",
                message: format!(
                    "text \"{}\" has contrast {:.2}:1 against its background, WCAG AA needs {need}:1",
                    short(&ts.text),
                    ratio
                ),
                element: Some(i),
                at: Some(bx(f)),
                source: None,
            });
        }
    }

    fn lint_image(&self, i: usize, out: &mut Vec<Lint>) {
        let l = &self.lbinds[i];
        if l.el != El::Image {
            return;
        }
        let t = crate::core::reactive::Tracker::new(&self.store);
        if let Err(e) = super::image_result(&self.images, &l.arg, &t) {
            let f = frame_of(self.store.get(l.frame));
            out.push(Lint {
                rule: "image",
                message: format!("the image shows nothing: {e}"),
                element: Some(i),
                at: Some(bx(f)),
                source: None,
            });
        }
    }

    fn lint_offscreen(&self, i: usize, ctx: Ctx, out: &mut Vec<Lint>) {
        let l = &self.lbinds[i];
        let f = frame_of(self.store.get(l.frame));
        if ctx.clipped || f.width() <= 0.0 || f.height() <= 0.0 {
            return;
        }
        let (w, h) = self.size;
        let t = 0.5;
        let inside = f.x0 >= -t && f.y0 >= -t && f.x1 <= w + t && f.y1 <= h + t;
        if inside {
            return;
        }
        let none = f.x1 <= 0.0 || f.y1 <= 0.0 || f.x0 >= w || f.y0 >= h;
        out.push(Lint {
            rule: "off-screen",
            message: format!(
                "{} element is {} outside the {w}x{h} screen",
                self.el_name(i),
                if none { "fully" } else { "partly" }
            ),
            element: Some(i),
            at: Some(bx(f)),
            source: None,
        });
    }

    fn el_name(&self, i: usize) -> String {
        let l = &self.lbinds[i];
        match &l.comp {
            Some(c) => format!("{c} ({})", super::dump::kind(l.el)),
            None => super::dump::kind(l.el).to_string(),
        }
    }

    fn lint_targets(&self, si: usize, order: &[(usize, Ctx)], out: &mut Vec<Lint>) {
        let st = &self.store;
        let r: &dyn Read = st;
        let by_frame: HashMap<usize, (usize, Ctx)> =
            order.iter().map(|&(i, c)| (self.lbinds[i].frame.id(), (i, c))).collect();
        for t in self.targets.iter().filter(|t| t.screen == si) {
            let Some(&(i, ctx)) = by_frame.get(&t.frame.id()) else { continue };
            if !ctx.shown || ctx.disabled || self.lbinds[i].el == El::Scroll {
                continue;
            }
            if !t.vis.iter().all(|(e, sc)| eval(e, sc, r).truthy()) {
                continue;
            }
            let acts = t.handlers.iter().any(|h| ["click", "press", "release", "drag", "key"].contains(&h.0.as_str()))
                || t.focusable.as_ref().is_some_and(|(e, sc)| eval(e, sc, r).truthy());
            let f = frame_of(st.get(t.frame));
            if acts && (f.width() < MIN_TARGET || f.height() < MIN_TARGET) {
                out.push(Lint {
                    rule: "target-size",
                    message: format!(
                        "{} takes input but is {}x{} px, under {MIN_TARGET}x{MIN_TARGET}",
                        self.el_name(i),
                        f.width().round(),
                        f.height().round()
                    ),
                    element: Some(i),
                    at: Some(bx(f)),
                    source: None,
                });
            }
        }
    }

    fn lint_unused(&self, out: &mut Vec<Lint>) {
        for file in self.files.iter() {
            let src = &file.source;
            for c in &file.components {
                let mut reads = vec![];
                reads_in(&c.body, &mut reads);
                for p in &c.params {
                    if !reads.contains(&p.name.text) {
                        out.push(Lint {
                            rule: "unused",
                            message: format!("parameter `{}` of component {} is never read", p.name.text, c.name.text),
                            element: None,
                            at: None,
                            source: Some(at(src, p.name.span)),
                        });
                    }
                }
                for item in &c.body.items {
                    if let Item::Decl { kind, name, .. } = item
                        && !reads.contains(&name.text)
                    {
                        let k = match kind {
                            DeclKind::In => "in",
                            DeclKind::Out => "out",
                            DeclKind::Prop => "prop",
                        };
                        out.push(Lint {
                            rule: "unused",
                            message: format!("`{k} {}` of component {} is never read", name.text, c.name.text),
                            element: None,
                            at: None,
                            source: Some(at(src, name.span)),
                        });
                    }
                }
            }
            for sc in &file.screens {
                let mut reads = vec![];
                reads_in(&sc.body, &mut reads);
                for item in &sc.body.items {
                    // `out` values are read by the app
                    if let Item::Decl { kind: kind @ (DeclKind::In | DeclKind::Prop), name, .. } = item
                        && !reads.contains(&name.text)
                    {
                        let k = if matches!(kind, DeclKind::In) { "in" } else { "prop" };
                        out.push(Lint {
                            rule: "unused",
                            message: format!("`{k} {}` of screen {} is never read", name.text, sc.name.text),
                            element: None,
                            at: None,
                            source: Some(at(src, name.span)),
                        });
                    }
                }
            }
        }
    }
}
