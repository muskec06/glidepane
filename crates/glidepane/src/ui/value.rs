//! Run-time values of the UI language and the expression evaluator.
//! Numbers carry no unit: lengths in px, angles in degrees, durations in ms,
//! `25%` is 0.25.

use crate::core::Color;
use crate::core::kurbo::{Arc as KArc, BezPath, Point, Shape, Vec2};
use crate::core::reactive::{Signal, Store, Tracker};
use glidepane_lang::ast::{Expr, ExprKind, StrPart};
use glidepane_lang::lexer::Unit;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Value {
    #[default]
    None,
    Num(f64),
    Bool(bool),
    Str(String),
    Color(Color),
    /// CSS-style angle in degrees (180 = top to bottom) and evenly spaced colours.
    Linear(f64, Vec<Color>),
    Point(f64, f64),
    Path(Rc<BezPath>),
    List(Rc<Vec<Value>>),
    /// A keyword such as `fill`, `center`, `round`.
    Word(String),
    /// An element's box: x, y, w, h.
    Frame([f64; 4]),
    /// Named fields: the `event` of a handler (`event.x`, `event.value`).
    Record(Rc<Vec<(String, Value)>>),
    /// Item `i` of a repeat over a changing list, read when used (only as a
    /// local of the repeat's scopes).
    Item(Rc<ItemRef>),
}

/// The list expression of a repeat, its scope and an index.
pub struct ItemRef {
    pub over: Expr,
    pub scope: Rc<Scope>,
    pub i: usize,
}

impl PartialEq for ItemRef {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.scope, &o.scope) && self.i == o.i
    }
}

impl std::fmt::Debug for ItemRef {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "item {}", self.i)
    }
}

/// Item `i` of `over` (a list, or a count: then `i` itself).
pub fn item_of(over: &Value, i: usize) -> Value {
    match over {
        Value::List(l) => l.get(i).cloned().unwrap_or_default(),
        _ => Value::Num(i as f64),
    }
}

/// How many items a repeat over `over` has.
pub fn count_of(over: &Value) -> usize {
    match over {
        Value::List(l) => l.len(),
        v => v.num().max(0.0) as usize,
    }
}

impl Value {
    pub fn num(&self) -> f64 {
        match self {
            Value::Num(v) => *v,
            Value::Bool(b) => *b as u8 as f64,
            Value::Str(s) => s.trim().parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Num(v) => *v != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::None => false,
            _ => true,
        }
    }
    pub fn color(&self) -> Option<Color> {
        match self {
            Value::Color(c) => Some(*c),
            Value::Linear(_, cs) => cs.first().copied(),
            Value::Word(w) if w == "transparent" => Some(Color::rgba(0, 0, 0, 0)),
            _ => None,
        }
    }
    pub fn word(&self) -> Option<&str> {
        match self {
            Value::Word(w) => Some(w),
            _ => None,
        }
    }
    pub fn text(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Num(v) => fmt_num(*v, None),
            Value::Bool(b) => b.to_string(),
            Value::Word(w) => w.clone(),
            Value::None => String::new(),
            other => format!("{other:?}"),
        }
    }
}

pub fn fmt_num(v: f64, decimals: Option<u8>) -> String {
    match decimals {
        Some(d) => format!("{v:.*}", d as usize),
        None if v.fract() == 0.0 && v.abs() < 1e15 => format!("{}", v as i64),
        None => format!("{v}"),
    }
}

/// [`fmt_num`] with at least `pad` digits before the point (zeros in
/// front, after a minus sign); with `pad` and no `decimals`, no decimals.
pub fn fmt_padded(v: f64, decimals: Option<u8>, pad: Option<u8>) -> String {
    let Some(w) = pad else { return fmt_num(v, decimals) };
    if !v.is_finite() {
        return fmt_num(v, decimals);
    }
    let d = decimals.unwrap_or(0) as usize;
    let body = format!("{:.*}", d, v.abs());
    let int_len = body.find('.').unwrap_or(body.len());
    let zeros = (w as usize).saturating_sub(int_len);
    // -0.4 rounds to "0": no minus sign then
    let neg = v < 0.0 && body.bytes().any(|b| b.is_ascii_digit() && b != b'0');
    format!("{}{}{body}", if neg { "-" } else { "" }, "0".repeat(zeros))
}

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Num(v)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self {
        Value::Num(v as f64)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Value::Num(v as f64)
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Str(v.into())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::Str(v)
    }
}
impl From<Color> for Value {
    fn from(v: Color) -> Self {
        Value::Color(v)
    }
}
impl From<Vec<f64>> for Value {
    fn from(v: Vec<f64>) -> Self {
        Value::List(Rc::new(v.into_iter().map(Value::Num).collect()))
    }
}
impl From<Vec<f32>> for Value {
    fn from(v: Vec<f32>) -> Self {
        Value::List(Rc::new(v.into_iter().map(|x| Value::Num(x as f64)).collect()))
    }
}
impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Value::List(Rc::new(v))
    }
}

/// Reads signals: through a Tracker (records dependencies) or the Store.
pub trait Read {
    fn read(&self, s: Signal<Value>) -> Value;
}

impl Read for Tracker<'_> {
    fn read(&self, s: Signal<Value>) -> Value {
        self.get(s).clone()
    }
}

impl Read for Store {
    fn read(&self, s: Signal<Value>) -> Value {
        self.get(s).clone()
    }
}

/// A handler of a component's event where the component is used: its
/// statements and the caller's scope.
pub type Relayed = (Vec<glidepane_lang::ast::Stmt>, Rc<Scope>);

/// Theme token name → its current value.
pub type Tokens = Rc<HashMap<String, Signal<Value>>>;

/// The declarations of one component instance or the screen.
pub struct Env {
    /// in / out / prop of the owner.
    pub decls: HashMap<String, Signal<Value>>,
    /// Parameters given by the caller: expression and the caller's scope.
    pub params: HashMap<String, (Expr, Rc<Scope>)>,
    /// Parameter defaults, evaluated in this env.
    pub defaults: HashMap<String, Expr>,
    /// `pressed`, `hovered` of this component instance (or the screen).
    pub pressed: Signal<Value>,
    pub hovered: Signal<Value>,
    /// Keyboard focus is on this instance's focusable element.
    pub focused: Signal<Value>,
    /// Frame time in ms, for `loop(..)`.
    pub clock: Signal<Value>,
    /// The screen's box (`root.w`, `root.h`).
    pub root: Signal<Value>,
    /// Theme tokens; `Ui::set_theme` sets them, so reads are tracked.
    pub tokens: Tokens,
    /// Events the owner declared.
    pub events: Vec<String>,
    /// For a component instance: the caller's handlers of the component's
    /// own events (`on change` where it is used), run by `emit`.
    pub relay: HashMap<String, Vec<Relayed>>,
    /// The folder of the file the owner is written in (relative image paths).
    pub dir: Rc<std::path::PathBuf>,
}

/// Where an expression is evaluated: its env, repeat variables and boxes.
pub struct Scope {
    pub env: Rc<Env>,
    pub locals: Vec<(String, Value)>,
    pub frame: Signal<Value>,
    pub parent_frame: Signal<Value>,
}

impl Scope {
    /// A scope for a child element: same env and locals, new boxes.
    pub fn child(&self, frame: Signal<Value>, parent_frame: Signal<Value>) -> Scope {
        Scope { env: self.env.clone(), locals: self.locals.clone(), frame, parent_frame }
    }
}

fn frame_field(f: &Value, field: &str) -> Value {
    if let Value::Record(fields) = f {
        return fields.iter().find(|(k, _)| k == field).map(|(_, v)| v.clone()).unwrap_or_default();
    }
    if let Value::Frame([x, y, w, h]) = f {
        Value::Num(match field {
            "x" => *x,
            "y" => *y,
            "w" => *w,
            _ => *h,
        })
    } else {
        Value::Num(0.0)
    }
}

/// Values by (env or scope, reader, name).
type Memo = HashMap<(usize, usize, String), Value>;

thread_local! {
    /// Nesting of [`eval`] and the values of component parameters and
    /// defaults read during the outermost call: a parameter read twice is
    /// evaluated once (chains like `x: x + x` would otherwise take 2^depth).
    static EVAL: std::cell::RefCell<(usize, Memo)> = Default::default();
}

pub fn eval(e: &Expr, sc: &Scope, r: &dyn Read) -> Value {
    EVAL.with(|m| {
        let mut m = m.borrow_mut();
        if m.0 == 0 {
            m.1.clear();
        }
        m.0 += 1;
    });
    let v = eval_expr(e, sc, r);
    EVAL.with(|m| m.borrow_mut().0 -= 1);
    v
}

/// [`eval`] of a parameter or default, once per outermost evaluation.
fn memo(key: (usize, &str), r: &dyn Read, f: impl FnOnce() -> Value) -> Value {
    let k = (key.0, r as *const dyn Read as *const () as usize, key.1.to_string());
    if let Some(v) = EVAL.with(|m| m.borrow().1.get(&k).cloned()) {
        return v;
    }
    let v = f();
    EVAL.with(|m| m.borrow_mut().1.insert(k, v.clone()));
    v
}

/// Longest string a `.gp` expression can build (as long as a literal).
fn capped(mut s: String) -> Value {
    if s.len() > glidepane_lang::parser::MAX_STRING {
        let mut end = glidepane_lang::parser::MAX_STRING;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    Value::Str(s)
}

fn eval_expr(e: &Expr, sc: &Scope, r: &dyn Read) -> Value {
    match &e.kind {
        ExprKind::Number(v, u) => Value::Num(match u {
            Unit::S => v * 1000.0,
            Unit::Percent => v / 100.0,
            _ => *v,
        }),
        ExprKind::Bool(b) => Value::Bool(*b),
        ExprKind::Color(c) => Value::Color(Color::rgba((c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8, *c as u8)),
        ExprKind::Str(parts) => {
            let mut s = String::new();
            for p in parts {
                match p {
                    _ if s.len() > glidepane_lang::parser::MAX_STRING => break,
                    StrPart::Lit(l) => s.push_str(l),
                    StrPart::Expr { expr, decimals, pad } => match eval(expr, sc, r) {
                        Value::Num(v) => s.push_str(&fmt_padded(v, *decimals, *pad)),
                        v => s.push_str(&v.text()),
                    },
                }
            }
            capped(s)
        }
        ExprKind::Token(t) => sc.env.tokens.get(t).map(|s| r.read(*s)).unwrap_or_default(),
        ExprKind::Name(n) => name(n, sc, r),
        ExprKind::Field(base, f) => {
            let b = eval(base, sc, r);
            frame_field(&b, &f.text)
        }
        ExprKind::Index(list, i) => match (eval(list, sc, r), eval(i, sc, r).num()) {
            (Value::List(l), i) if i >= 0.0 => l.get(i as usize).cloned().unwrap_or_default(),
            _ => Value::None,
        },
        ExprKind::List(items) => Value::List(Rc::new(items.iter().map(|i| eval(i, sc, r)).collect())),
        ExprKind::Unary(op, x) => {
            let v = eval(x, sc, r);
            if *op == "!" { Value::Bool(!v.truthy()) } else { Value::Num(-v.num()) }
        }
        ExprKind::Binary(op, a, b) => {
            let (a, b) = (eval(a, sc, r), eval(b, sc, r));
            match *op {
                "&&" => Value::Bool(a.truthy() && b.truthy()),
                "||" => Value::Bool(a.truthy() || b.truthy()),
                "==" => Value::Bool(a == b),
                "!=" => Value::Bool(a != b),
                "<" => Value::Bool(a.num() < b.num()),
                "<=" => Value::Bool(a.num() <= b.num()),
                ">" => Value::Bool(a.num() > b.num()),
                ">=" => Value::Bool(a.num() >= b.num()),
                "+" => match (&a, &b) {
                    (Value::Str(x), y) => capped(format!("{x}{}", y.text())),
                    (x, Value::Str(y)) => capped(format!("{}{y}", x.text())),
                    _ => Value::Num(a.num() + b.num()),
                },
                "-" => Value::Num(a.num() - b.num()),
                "*" => Value::Num(a.num() * b.num()),
                "/" => Value::Num(if b.num() == 0.0 { 0.0 } else { a.num() / b.num() }),
                _ => Value::Num(if b.num() == 0.0 { 0.0 } else { a.num() % b.num() }),
            }
        }
        ExprKind::Cond(c, a, b) => {
            if eval(c, sc, r).truthy() {
                eval(a, sc, r)
            } else {
                eval(b, sc, r)
            }
        }
        // 0 → 1 every `ms`, repeating (busy indicators)
        ExprKind::Call(f, args) if f.text == "loop" => {
            let ms = args.first().map_or(1000.0, |a| eval(a, sc, r).num()).max(1.0);
            Value::Num(r.read(sc.env.clock).num().rem_euclid(ms) / ms)
        }
        ExprKind::Call(f, args) => {
            let a: Vec<Value> = args.iter().map(|x| eval(x, sc, r)).collect();
            call(&f.text, &a)
        }
    }
}

fn name(n: &str, sc: &Scope, r: &dyn Read) -> Value {
    if let Some((_, v)) = sc.locals.iter().rev().find(|(k, _)| k == n) {
        if let Value::Item(it) = v {
            return item_of(&eval(&it.over, &it.scope, r), it.i);
        }
        return v.clone();
    }
    let env = &sc.env;
    if let Some(s) = env.decls.get(n) {
        return r.read(*s);
    }
    if let Some((expr, caller)) = env.params.get(n) {
        return memo((Rc::as_ptr(env) as usize, n), r, || eval(expr, caller, r));
    }
    if let Some(d) = env.defaults.get(n) {
        return memo((sc as *const Scope as usize, n), r, || eval(d, sc, r));
    }
    match n {
        "parent" => r.read(sc.parent_frame),
        "root" => r.read(env.root),
        "w" | "h" => frame_field(&r.read(sc.frame), n),
        "pressed" => r.read(env.pressed),
        "hovered" => r.read(env.hovered),
        "focused" => r.read(env.focused),
        "transparent" => Value::Color(Color::rgba(0, 0, 0, 0)),
        _ => Value::Word(n.to_string()),
    }
}

/// An arc; a sweep beyond a full turn is one turn and a radius beyond
/// [`MAX_COORD`] (or any non-finite value) draws nothing, so a hostile file
/// cannot make kurbo emit millions of segments.
fn arc_path(cx: f64, cy: f64, radius: f64, from: f64, to: f64) -> BezPath {
    let to = from + (to - from).clamp(-360.0, 360.0);
    if ![cx, cy, radius, from, to].iter().all(|v| v.is_finite()) || radius.abs() > MAX_COORD {
        return BezPath::new();
    }
    KArc::new(Point::new(cx, cy), Vec2::new(radius, radius), from.to_radians(), (to - from).to_radians(), 0.0)
        .into_path(0.1)
}

const MAX_COORD: f64 = 1e5;

fn points(v: &Value) -> Vec<Point> {
    match v {
        Value::List(items) => items
            .iter()
            .filter_map(|p| match p {
                Value::Point(x, y) => Some(Point::new(*x, *y)),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

/// Points of `values` across `w` x `h`: `lo` at the bottom, `hi` at the top
/// (0 and 1 when not given or equal); values that are not finite are left out.
fn plot(values: &Value, w: f64, h: f64, lo: f64, hi: f64) -> Vec<Point> {
    let Value::List(items) = values else { return vec![] };
    let (lo, span) = if hi.is_finite() && lo.is_finite() && hi != lo { (lo, hi - lo) } else { (0.0, 1.0) };
    let n = items.len();
    items
        .iter()
        .enumerate()
        .filter(|(_, v)| v.num().is_finite())
        .map(|(i, v)| {
            let y = (h - (v.num() - lo) / span * h).clamp(-MAX_COORD, MAX_COORD);
            Point::new(if n > 1 { i as f64 * w / (n - 1) as f64 } else { 0.0 }, y)
        })
        .collect()
}

fn poly(pts: &[Point]) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in pts.iter().enumerate() {
        if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
    }
    p
}

fn shade(c: Color, k: f64) -> Color {
    let f = |x: u8| (x as f64 * k).round().clamp(0.0, 255.0) as u8;
    Color::rgba(f(c.r), f(c.g), f(c.b), c.a)
}

fn call(f: &str, a: &[Value]) -> Value {
    let n = |i: usize| a.get(i).map_or(0.0, Value::num);
    let c = |i: usize| a.get(i).and_then(Value::color).unwrap_or(Color::rgba(0, 0, 0, 0));
    match f {
        "round" => Value::Num(n(0).round()),
        "floor" => Value::Num(n(0).floor()),
        "ceil" => Value::Num(n(0).ceil()),
        "abs" => Value::Num(n(0).abs()),
        "min" | "max" | "sum" | "avg" => {
            // one list argument: its items; otherwise the arguments
            let v: Vec<f64> = match a {
                [Value::List(l)] => l.iter().map(Value::num).collect(),
                _ => a.iter().map(Value::num).collect(),
            };
            Value::Num(match (f, v.is_empty()) {
                (_, true) => 0.0,
                ("min", _) => v.iter().copied().fold(f64::INFINITY, f64::min),
                ("max", _) => v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                ("sum", _) => v.iter().sum(),
                _ => v.iter().sum::<f64>() / v.len() as f64,
            })
        }
        // max/min, not f64::clamp: that panics on NaN bounds
        "clamp" => Value::Num(n(0).max(n(1).min(n(2))).min(n(2).max(n(1)))),
        "sin" => Value::Num(n(0).to_radians().sin()),
        "cos" => Value::Num(n(0).to_radians().cos()),
        // internal: the condition of a repeat slot (no `.gp` name has `#`)
        "#count" => Value::Num(a.first().map_or(0, count_of) as f64),
        "find" => Value::Num(match (a.first(), a.get(1)) {
            (Some(Value::List(l)), Some(v)) => l.iter().position(|x| x == v).map_or(-1.0, |i| i as f64),
            _ => -1.0,
        }),
        "len" => Value::Num(match a.first() {
            Some(Value::List(l)) => l.len() as f64,
            Some(Value::Str(s)) => s.chars().count() as f64,
            _ => 0.0,
        }),
        "darker" => Value::Color(shade(c(0), 1.0 - n(1))),
        "lighter" => Value::Color(c(0).mix(Color::rgba(255, 255, 255, c(0).a), n(1))),
        "mix" => Value::Color(c(0).mix(c(1), n(2))),
        "alpha" => Value::Color(c(0).with_alpha((n(1).clamp(0.0, 1.0) * 255.0).round() as u8)),
        "linear" => Value::Linear(n(0), (1..a.len()).map(c).collect()),
        "radial" => Value::Linear(180.0, (0..a.len()).map(c).collect()),
        "arc" => Value::Path(Rc::new(arc_path(n(0), n(1), n(2), n(3), n(4)))),
        "polar" => {
            let t = n(3).to_radians();
            Value::Point(n(0) + n(2) * t.cos(), n(1) + n(2) * t.sin())
        }
        "line" => Value::Path(Rc::new(poly(&points(&Value::List(Rc::new(a.to_vec())))))),
        "polyline" => Value::Path(Rc::new(poly(&points(a.first().unwrap_or(&Value::None))))),
        "plot" => {
            let (lo, hi) = if a.len() >= 5 { (n(3), n(4)) } else { (0.0, 1.0) };
            Value::Path(Rc::new(poly(&plot(a.first().unwrap_or(&Value::None), n(1), n(2), lo, hi))))
        }
        "plot_area" => {
            let (w, h) = (n(1), n(2));
            let (lo, hi) = if a.len() >= 5 { (n(3), n(4)) } else { (0.0, 1.0) };
            let mut pts = plot(a.first().unwrap_or(&Value::None), w, h, lo, hi);
            if pts.is_empty() {
                return Value::Path(Rc::new(BezPath::new()));
            }
            pts.push(Point::new(w, h));
            pts.push(Point::new(0.0, h));
            let mut p = poly(&pts);
            p.close_path();
            Value::Path(Rc::new(p))
        }
        "icon" => {
            let d = match a.first() {
                Some(Value::Str(s)) => glidepane_lang::icons::icon(s),
                _ => None,
            };
            Value::Path(Rc::new(d.and_then(|d| BezPath::from_svg(d).ok()).unwrap_or_default()))
        }
        "svg" => match a.first() {
            Some(Value::Str(s)) => Value::Path(Rc::new(BezPath::from_svg(s).unwrap_or_default())),
            _ => Value::Path(Rc::new(BezPath::new())),
        },
        _ => Value::None,
    }
}
