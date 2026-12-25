//! Runs a `.gp` screen (docs/ui-language-v0.md): builds the scene and the
//! layout from the checked AST and keeps them up to date through bindings on
//! the reactive store.
//!
//! - Every element gets a layout node and a frame signal (its box in screen
//!   coordinates); rect, text and path also get a flat scene node whose
//!   binding reads the frame and the element's properties.
//! - `in` and `out` are signals the app reads and writes with `set` / `get`;
//!   `prop` is a binding. `animate` (a `prop` or an element property) runs
//!   every number inside the value (colours, points, lists) through the
//!   Animator: tween or spring per component.
//! - `repeat` is expanded when the screen is built; `if` binds visibility;
//!   `enter` / `leave` on an element play when its visibility changes.
//! - An element with `enter`/`leave`, or a group with `opacity`, `clip`,
//!   `rotate` or `scale`, gets a scene group that holds its drawing.
//! - Pointer input (`pointer`) runs `on click/press/release/hover/leave`
//!   handlers of the topmost element under the pointer.

mod dump;
mod field;
pub(crate) mod images;
pub use images::{MAX_APP_IMAGES, MAX_IMAGE_FILE, MAX_IMAGE_PIXELS};
mod lint;
mod reload;
mod value;

pub use lint::{Lint, lints_json};
pub use reload::Reloaded;
use value::Tokens;
pub use value::{Value, fmt_num, fmt_padded};

use crate::core::Color;
use crate::core::anim::{Animator, Easing as AnimEasing, Spring};
use crate::core::kurbo::{Affine, Point, Rect, RoundedRect};
use crate::core::reactive::{Signal, Store, Tracker, stale};
use crate::core::scene::{Align, IRect, NodeId, NodeKind as SKind, Paint, Scene, StrokeStyle};
use crate::demo::SharedFonts;
use crate::layout::{Al, Dim, Kind as LKind, Layout, Style, TextStyle};
use glidepane_lang::ast::{Block, Child, Component, DeclKind, Easing, Expr, File, Item, Property, Stmt, Timing, Type};
use glidepane_lang::{Error, Loader};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use value::{Env, ItemRef, Read, Scope, count_of, eval, item_of};

type Deps = Vec<(usize, u64)>;
type Callback = Box<dyn FnMut(&mut Ui)>;
/// A timer of the app: interval (ms), next time (ms), what it does.
type Timer = (f64, f64, Box<dyn FnMut(&mut Ui, f64)>);

/// A `prop` binding of a component or the screen.
struct PropBind {
    signal: Signal<Value>,
    expr: Expr,
    scope: Rc<Scope>,
    deps: Deps,
    anim: Option<Anim>,
    first: bool,
}

/// An animated value: every number in it has its own signal in the Animator.
struct Anim {
    timing: Timing,
    scope: Rc<Scope>,
    aux: Vec<Signal<f64>>,
    /// The last target; its non-numeric parts are kept as they are.
    template: Value,
}

/// Properties of one element with the scope each was written in; animated
/// ones are read from their signal (a list of the property's values).
#[derive(Clone)]
struct Props {
    list: Vec<(Property, Rc<Scope>)>,
    anim: Vec<(String, Signal<Value>)>,
}

impl Props {
    fn new(list: Vec<(Property, Rc<Scope>)>) -> Self {
        Props { list, anim: vec![] }
    }
    fn get(&self, name: &str) -> Option<&(Property, Rc<Scope>)> {
        self.list.iter().rev().find(|(p, _)| p.name.text == name)
    }
    fn values(&self, name: &str, r: &dyn Read) -> Option<Vec<Value>> {
        if let Some((_, s)) = self.anim.iter().find(|(n, _)| n == name) {
            return match r.read(*s) {
                Value::List(l) => Some(l.as_ref().clone()),
                _ => None,
            };
        }
        self.get(name).map(|(p, sc)| p.values.iter().map(|e| eval(e, sc, r)).collect())
    }
    fn one(&self, name: &str, r: &dyn Read) -> Option<Value> {
        self.values(name, r).and_then(|v| v.into_iter().next())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum El {
    Group,
    Rect,
    Text,
    Field,
    Path,
    Image,
    Row,
    Column,
    Grid,
    Scroll,
}

/// A layout node's binding: style (and text) from properties.
struct LBind {
    node: usize,
    el: El,
    props: Props,
    arg: Option<(Expr, Rc<Scope>)>,
    frame: Signal<Value>,
    deps: Deps,
    /// `Vis::layout` of the element; `gone` is its last value negated.
    conds: Conds,
    gone: bool,
    /// Layout node of the parent element (or the screen root); the
    /// component it is the base element of (scene dump).
    parent: usize,
    comp: Option<Rc<str>>,
    /// In a `layer: overlay` element: drawn above the rest (lints).
    overlay: bool,
}

type Conds = Rc<Vec<(Expr, Rc<Scope>)>>;

/// Conditions that must all hold for an element to show (`if`, `visible`):
/// `draw` for its scene nodes, `hit` for pointer input. Below an element with
/// `enter`/`leave` its group shows and hides the drawing, so `draw` restarts.
#[derive(Clone, Default)]
struct Vis {
    draw: Conds,
    hit: Conds,
    /// Conditions of `if`s (and repeat slots): false takes the element out
    /// of the layout; `visible: false` keeps its space.
    layout: Conds,
}

impl Vis {
    /// `cond: false` hides; `in_layout`: it also frees the layout space.
    fn with(&self, e: Expr, sc: Rc<Scope>, in_layout: bool) -> Vis {
        let push = |c: &Conds| {
            let mut v = c.as_ref().clone();
            v.push((e.clone(), sc.clone()));
            Rc::new(v)
        };
        let layout = if in_layout { push(&self.layout) } else { self.layout.clone() };
        Vis { draw: push(&self.draw), hit: push(&self.hit), layout }
    }
}

fn visible(vis: &Conds, r: &dyn Read) -> bool {
    vis.iter().all(|(e, sc)| eval(e, sc, r).truthy())
}

/// One `enter` / `leave` effect with its duration (ms).
#[derive(Clone, Debug, PartialEq)]
enum Effect {
    Fade(f64),
    Slide(f64, f64, f64),
    Scale(f64, f64),
    /// `delay 40ms`: the effects start that much later.
    Delay(f64),
}

impl Effect {
    fn duration(&self) -> f64 {
        match self {
            Effect::Fade(d) | Effect::Slide(_, _, d) | Effect::Scale(_, d) => *d,
            Effect::Delay(_) => 0.0,
        }
    }
}

fn delay_of(effects: &[Effect]) -> f64 {
    effects.iter().map(|e| if let Effect::Delay(d) = e { d.max(0.0) } else { 0.0 }).sum()
}

/// `fade 200ms, slide 0 20 200ms` → effects (commas are not needed).
fn effects(values: &[Value]) -> Vec<Effect> {
    let mut out = vec![];
    let mut i = 0;
    while i < values.len() {
        let Some(w) = values[i].word() else {
            i += 1;
            continue;
        };
        let mut n = vec![];
        i += 1;
        while i < values.len() && values[i].word().is_none() {
            n.push(values[i].num());
            i += 1;
        }
        let at = |k: usize| n.get(k).copied().unwrap_or(0.0);
        match (w, n.len()) {
            ("fade", 1..) => out.push(Effect::Fade(at(0))),
            ("slide", 3..) => out.push(Effect::Slide(at(0), at(1), at(2))),
            ("scale", 2..) => out.push(Effect::Scale(at(0), at(1))),
            ("delay", 1..) => out.push(Effect::Delay(at(0))),
            _ => {}
        }
    }
    out
}

/// Shows and hides an element with its `enter` / `leave` effects.
struct Presence {
    /// 0 hidden .. 1 shown, linear in time.
    p: Signal<f64>,
    /// The current target (the conditions hold).
    shown: Signal<Value>,
    conds: Conds,
    deps: Deps,
    first: bool,
    enter: Rc<Vec<Effect>>,
    leave: Rc<Vec<Effect>>,
}

/// Opacity, offset and scale of a presence at `p`.
fn presence_state(p: f64, shown: bool, enter: &[Effect], leave: &[Effect]) -> (f64, (f64, f64), f64) {
    let (effects, total) = if shown { (enter, p) } else { (leave, 1.0 - p) };
    let span = effects.iter().map(Effect::duration).fold(0.0, f64::max);
    let (mut opacity, mut offset, mut scale) = (1.0, (0.0, 0.0), 1.0);
    for e in effects {
        let d = e.duration().max(1e-9);
        let x = AnimEasing::EaseOut.apply((total * span / d).clamp(0.0, 1.0));
        // a: how much of the element shows (1 = fully).
        let a = if shown { x } else { 1.0 - x };
        match e {
            Effect::Fade(_) => opacity *= a,
            Effect::Slide(dx, dy, _) => offset = (offset.0 + dx * (1.0 - a), offset.1 + dy * (1.0 - a)),
            Effect::Scale(s, _) => scale *= s + (1.0 - s) * a,
            Effect::Delay(_) => {}
        }
    }
    if effects.is_empty() && !shown {
        opacity = 0.0;
    }
    (opacity, offset, scale)
}

type Handler = (String, Vec<Stmt>, Rc<Scope>);

/// An element with pointer handlers.
struct Target {
    screen: usize,
    frame: Signal<Value>,
    vis: Conds,
    env: Rc<Env>,
    handlers: Vec<Handler>,
    /// `focusable` and its scope.
    focusable: Option<(Expr, Rc<Scope>)>,
    /// `keep_focus` and its scope: a press leaves the focus alone.
    keep_focus: Option<(Expr, Rc<Scope>)>,
    /// `hold` (ms) and its scope: `on hold` runs after a press this long.
    hold: Option<(Expr, Rc<Scope>)>,
    /// In a `layer: overlay` element: hit before the others.
    overlay: bool,
    /// Boxes of the scrolls around it: it is hit only inside all of them.
    clips: Rc<Vec<Signal<Value>>>,
    /// Index in `Ui::fields` when the element is a `field`.
    field: Option<usize>,
}

/// A `field`: its text binding and editing state.
struct FieldBind {
    text: (Expr, Rc<Scope>),
    props: Props,
    frame: Signal<Value>,
    caret: Signal<Value>,
    anchor: Signal<Value>,
    focus: Signal<Value>,
}

/// Where a field's text sits: the text, font, caret and anchor x (from the
/// text start), horizontal scroll, text top and line height.
struct FieldGeom {
    text: String,
    size: f32,
    weight: f32,
    cx: f64,
    ax: f64,
    off: f64,
    y: f64,
    th: f64,
}

fn field_geom(fonts: &SharedFonts, fb: &FieldBind, r: &dyn Read) -> FieldGeom {
    let f = frame_of(&r.read(fb.frame));
    let mut ts = text_style(&fb.props, &Some(fb.text.clone()), r);
    if is_secret(&fb.props, r) {
        ts.text = mask(&ts.text);
    }
    let n = ts.text.chars().count();
    let clamp = |s: Signal<Value>| (r.read(s).num().max(0.0) as usize).min(n);
    let (caret, anchor) = (clamp(fb.caret), clamp(fb.anchor));
    let mut fonts = fonts.borrow_mut();
    let mut adv = |i: usize| {
        let s: String = ts.text.chars().take(i).collect();
        fonts.advance(&s, ts.size, ts.weight) as f64
    };
    let (cx, ax) = (adv(caret), adv(anchor));
    let th = fonts.measure("Hg", None, ts.size, ts.weight, Some(1)).1 as f64;
    // keep the caret inside the box
    let off = (cx - (f.width() - 2.0)).max(0.0);
    FieldGeom { text: ts.text, size: ts.size, weight: ts.weight, cx, ax, off, y: f.y0 + (f.height() - th) / 2.0, th }
}

/// Enter or Space, whatever modifiers came down while it was held: letting
/// go of it must always end the press.
fn is_press_key(key: &str) -> bool {
    matches!(key.rsplit('+').next(), Some("Enter" | "Space"))
}

/// A `field` with `secret: true` draws a dot for each character.
fn is_secret(props: &Props, r: &dyn Read) -> bool {
    props.one("secret", r).is_some_and(|v| v.truthy())
}

fn mask(text: &str) -> String {
    "•".repeat(text.chars().count())
}

fn token(props: &Props, name: &str, r: &dyn Read) -> Option<Color> {
    props.list.first().and_then(|(_, sc)| sc.env.tokens.get(name)).and_then(|s| r.read(*s).color())
}

/// A theme switch in progress: colours move from `from` to the active theme.
struct ThemeAnim {
    from: Vec<(Signal<Value>, Color, Color)>,
    start: f64,
    ms: f64,
}

/// How `Ui::show` moves from one screen to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transition {
    None,
    /// Cross-fade over the given ms.
    Fade(f64),
    /// The new screen slides in from the right, the old one out to the left.
    Slide(f64),
    /// Back: the new screen slides in from the left.
    SlideBack(f64),
    /// A page stack forward: the new screen slides in from the right over the
    /// old one, which moves a third of the way left (parallax).
    Push(f64),
    /// A page stack back: the old screen slides out to the right, uncovering
    /// the new one coming back from a third of the way left.
    Pop(f64),
}

/// A built screen: its declarations, layout root and scene group.
struct ScreenState {
    name: String,
    group: NodeId,
    env: Rc<Env>,
    root: usize,
    /// Horizontal position in screen widths (0 = in place) and opacity.
    pos: Signal<f64>,
    alpha: Signal<f64>,
}

pub struct Ui {
    /// Elements built so far (all screens) and the first build limit hit.
    built: usize,
    build_error: Option<String>,
    store: Store,
    scene: Scene,
    layout: Layout,
    fonts: SharedFonts,
    animator: Animator,
    files: Rc<Vec<File>>,
    tokens: Tokens,
    /// Every theme of the files: name and token values.
    themes: Vec<(String, HashMap<String, Value>)>,
    theme: usize,
    /// Strings tables (translations) and the active one.
    strings: Vec<(String, HashMap<String, Value>)>,
    strings_on: usize,
    theme_anim: Option<ThemeAnim>,
    /// Tokens changed this frame: animated props take their new value at
    /// once (the switch itself is the motion).
    theme_frame: bool,
    /// The next frame repaints the whole screen (set by a reload).
    repaint: bool,
    /// While building: the component of the next element (scene dump).
    next_comp: Option<Rc<str>>,
    /// The files this UI was loaded from (hot reload).
    watch: Option<reload::Watch>,
    /// The first screen's props: its `fill` (or `$bg`) is the scene background.
    bg_props: Option<Props>,
    screens: Vec<ScreenState>,
    /// The screen that takes input.
    current: usize,
    /// While building: the screen being built.
    building: usize,
    props: Vec<PropBind>,
    presences: Vec<Presence>,
    lbinds: Vec<LBind>,
    /// While building: the scene node new drawing goes under.
    sparent: NodeId,
    targets: Vec<Target>,
    hover: Option<usize>,
    press: Option<usize>,
    /// When the press began (ms) and whether its `on hold` ran.
    press_at: f64,
    held: bool,
    /// The element with keyboard focus.
    focus: Option<usize>,
    fields: Vec<Rc<FieldBind>>,
    /// Text of the last copy or cut in a field.
    clipboard: String,
    /// The screen's size in its own units (the scene is `size * scale` pixels).
    size: (f64, f64),
    /// Drawing scale.
    scale: f64,
    /// The display's size in screen units for `size: fill` (None: 800 x 480).
    display: Option<(f64, f64)>,
    /// The first screen has `size: fill`.
    fills: bool,
    /// Pictures of `image` elements.
    images: Rc<std::cell::RefCell<images::Images>>,
    /// Keys sent by `key` statements, delivered after the handler.
    typed: Vec<String>,
    /// True while `typed` is being delivered: `key` in `on key` is dropped.
    typing: bool,
    /// Button state and position of the last `pointer` call.
    down: bool,
    last_pointer: (f64, f64),
    /// Emitted events of a screen and their values (`emit name(value)`).
    events: Vec<(String, Value)>,
    /// The value of the event whose `on` callbacks run now.
    event_value: Option<Value>,
    /// `press` comes from Enter or Space held down (`key_down`).
    key_press: bool,
    /// `events[..dispatched]` went to the callbacks already.
    dispatched: usize,
    callbacks: HashMap<String, Vec<Callback>>,
    /// `Ui::every` timers, run by `frame`.
    timers: Vec<Timer>,
    laid_out: bool,
    now: f64,
    /// `now` for `loop(..)`; set every frame.
    clock: Signal<Value>,
    /// While building: the overlay group of the screen, whether the element
    /// is inside a `layer: overlay` one, and the `on outside` zones open.
    overlay: NodeId,
    in_overlay: bool,
    zones: Vec<Zone>,
    open_zones: Vec<usize>,
    /// While building: the boxes of the scrolls the element is in.
    clips: Rc<Vec<Signal<Value>>>,
    scrolls: Vec<ScrollState>,
    /// The `max` of each scroll as a signal (for its thumb).
    scroll_max: Vec<Signal<Value>>,
    /// A press that may become a scroll drag.
    drag: Option<Drag>,
    /// A scroll moved: frames need placing again.
    replace: bool,
    last_frame: f64,
}

/// A `scroll` element.
struct ScrollState {
    target: usize,
    node: usize,
    vertical: bool,
    off: Signal<Value>,
    max: f64,
    /// Momentum in px/ms (0: still).
    vel: f64,
    /// Thumb opacity 0..1.
    thumb: Signal<f64>,
}

/// A press inside a scroll: becomes a drag after 6 px.
struct Drag {
    scroll: usize,
    origin: f64,
    start: f64,
    active: bool,
    /// Last sample (time, position) from an earlier frame, and the velocity.
    sample: (f64, f64),
    vel: f64,
}

/// A drag released after the pointer stood still this long (ms) stops.
const HOLD_MS: f64 = 80.0;

/// How far the covered page of a `Push` / `Pop` moves (screen widths).
const PARALLAX: f64 = 0.3;

/// Distance a press moves before it scrolls instead of clicking.
const DRAG_SLOP: f64 = 6.0;

/// An element with `on outside`: its box and the boxes of the overlays
/// inside it (with their conditions). A press in none of them runs it.
struct Zone {
    target: usize,
    boxes: Vec<(Signal<Value>, Conds)>,
}

/// What a screen is built from.
struct Builder<'a> {
    components: HashMap<&'a str, &'a Component>,
    /// The folder of each component's file (relative image paths).
    dirs: HashMap<&'a str, Rc<std::path::PathBuf>>,
    tokens: Tokens,
    clock: Signal<Value>,
    /// The box of the screen being built.
    root: Signal<Value>,
}

impl Ui {
    /// Loads `path` (its folder is the allowed folder) and builds `screen`
    /// (None: the first screen of the file).
    pub fn load(path: &Path, screen: Option<&str>, fonts: SharedFonts) -> Result<Ui, Vec<Error>> {
        Self::load_in(path, screen, fonts, None)
    }

    /// Like [`Ui::load`], reading only inside `allowed` folders (None: the
    /// file's folder). Reloads keep the same folders.
    pub fn load_in(
        path: &Path,
        screen: Option<&str>,
        fonts: SharedFonts,
        allowed: Option<&[std::path::PathBuf]>,
    ) -> Result<Ui, Vec<Error>> {
        let loader = loader_for(path, allowed).map_err(|e| vec![e])?;
        let program = loader.load(path)?;
        let name = match screen {
            Some(s) => s.to_string(),
            None => program.screens.first().map(|s| s.0.clone()).unwrap_or_default(),
        };
        let mut ui = Ui::new(program.files, fonts);
        ui.images.borrow_mut().allowed = loader.allowed().to_vec();
        ui.watch = Some(reload::Watch::new(path, &program.paths, allowed));
        ui.add_screen(&name);
        ui.check_built(path)?;
        Ok(ui)
    }

    /// The build limits (elements after run-time expansion, screen size) as
    /// a load error: a hostile file must not exhaust memory.
    /// A limit hit while building a screen after the load (a screen is
    /// built when first shown), once.
    pub fn take_build_error(&mut self) -> Option<String> {
        self.build_error.take()
    }

    pub(crate) fn check_built(&mut self, path: &Path) -> Result<(), Vec<Error>> {
        match self.build_error.take() {
            Some(m) => Err(vec![Error::bare(glidepane_lang::Kind::Limit, &path.display().to_string(), m)]),
            None => Ok(()),
        }
    }

    fn new(files: Vec<File>, fonts: SharedFonts) -> Ui {
        let mut store = Store::new();
        let images = Rc::new(std::cell::RefCell::new(images::Images::new(&mut store)));
        let clock = store.signal(Value::Num(0.0));
        // Every theme's values; the first theme is active.
        let empty = empty_scope(&mut store, Rc::new(HashMap::new()));
        let themes: Vec<(String, HashMap<String, Value>)> = files
            .iter()
            .flat_map(|f| f.themes.iter())
            .map(|th| {
                let vals = th
                    .tokens
                    .iter()
                    .filter_map(|t| Some((t.name.text.clone(), eval(t.values.first()?, &empty, &store))));
                (th.name.text.clone(), vals.collect())
            })
            .collect();
        let strings: Vec<(String, HashMap<String, Value>)> = files
            .iter()
            .flat_map(|f| f.strings.iter())
            .map(|st| {
                let vals = st
                    .tokens
                    .iter()
                    .filter_map(|t| Some((t.name.text.clone(), Value::Str(t.values.first()?.plain_str()?.into()))));
                (st.name.text.clone(), vals.collect())
            })
            .collect();
        let mut tokens = HashMap::new();
        for (k, v) in themes.first().map(|t| t.1.clone()).unwrap_or_default() {
            tokens.insert(k, store.signal(v));
        }
        for (k, v) in strings.first().map(|t| t.1.clone()).unwrap_or_default() {
            tokens.insert(k, store.signal(v));
        }
        Ui {
            built: 0,
            build_error: None,
            scene: Scene::new(1, 1, Color::rgb(0, 0, 0)),
            store,
            layout: Layout::new(),
            fonts,
            animator: Animator::new(),
            files: Rc::new(files),
            tokens: Rc::new(tokens),
            themes,
            theme: 0,
            strings,
            strings_on: 0,
            theme_anim: None,
            theme_frame: false,
            repaint: false,
            watch: None,
            next_comp: None,
            bg_props: None,
            screens: vec![],
            current: 0,
            building: 0,
            props: vec![],
            presences: vec![],
            lbinds: vec![],
            sparent: Scene::ROOT,
            targets: vec![],
            hover: None,
            press: None,
            press_at: 0.0,
            held: false,
            down: false,
            focus: None,
            fields: vec![],
            clipboard: String::new(),
            size: (800.0, 480.0),
            scale: 1.0,
            display: None,
            fills: false,
            images,
            typed: Vec::new(),
            typing: false,
            last_pointer: (f64::NAN, f64::NAN),
            events: vec![],
            event_value: None,
            key_press: false,
            dispatched: 0,
            callbacks: HashMap::new(),
            timers: vec![],
            laid_out: false,
            now: 0.0,
            overlay: Scene::ROOT,
            in_overlay: false,
            zones: vec![],
            open_zones: vec![],
            clips: Rc::default(),
            scrolls: vec![],
            scroll_max: vec![],
            drag: None,
            replace: false,
            last_frame: 0.0,
            clock,
        }
    }

    /// Builds screen `name` into its own scene group; the first one sets the
    /// scene size. Returns its index (None: no such screen).
    fn add_screen(&mut self, name: &str) -> Option<usize> {
        if let Some(i) = self.screens.iter().position(|s| s.name == name) {
            return Some(i);
        }
        let files = self.files.clone();
        let b = Builder {
            components: files.iter().flat_map(|f| f.components.iter()).map(|c| (c.name.text.as_str(), c)).collect(),
            dirs: files
                .iter()
                .flat_map(|f| {
                    let d = Rc::new(dir_of(&f.source.name));
                    f.components.iter().map(move |c| (c.name.text.as_str(), d.clone()))
                })
                .collect(),
            tokens: self.tokens.clone(),
            clock: self.clock,
            root: self.clock,
        };
        let sc = files.iter().flat_map(|f| f.screens.iter()).find(|s| s.name.text == name)?;
        let first = self.screens.is_empty();
        let index = self.screens.len();
        self.building = index;
        let frame = self.store.signal(Value::Frame([0.0; 4]));
        let b = Builder { root: frame, ..b };
        let mut env = self.env(&sc.body, HashMap::new(), HashMap::new(), &b);
        if let Some(f) = files.iter().find(|f| f.screens.iter().any(|s| s.name.text == name)) {
            env.dir = Rc::new(dir_of(&f.source.name));
        }
        let env = Rc::new(env);
        let scope = Rc::new(Scope { env: env.clone(), locals: vec![], frame, parent_frame: frame });
        self.decl_props(&sc.body, &scope);
        let props = Props::new(own_props(&sc.body, &scope));
        let bg = props
            .one("fill", &self.store)
            .and_then(|v| v.color())
            .or_else(|| b.tokens.get("bg").and_then(|s| self.store.get(*s).color()))
            .unwrap_or(Color::rgb(0, 0, 0));
        if first {
            self.bg_props = Some(props.clone());
            let size = props.values("size", &self.store).unwrap_or_default();
            self.fills = matches!(size.first(), Some(Value::Word(w)) if w == "fill");
            let (mut w, mut h) = if self.fills {
                self.display.unwrap_or((800.0, 480.0))
            } else {
                (size.first().map_or(800.0, Value::num), size.get(1).map_or(480.0, Value::num))
            };
            if !(w >= 1.0 && h >= 1.0 && w <= MAX_SIDE && h <= MAX_SIDE && w * h <= MAX_PIXELS) {
                self.build_error.get_or_insert(format!(
                    "screen size {w} x {h}: each side 1..{MAX_SIDE}, at most {MAX_PIXELS} pixels"
                ));
                (w, h) = (1.0, 1.0);
            }
            self.size = (w.floor(), h.floor());
            let (pw, ph) = self.pixels(self.scale);
            self.scene = Scene::new(pw, ph, bg);
            if self.scale != 1.0 {
                self.scene.set_root(Affine::scale(self.scale), pw, ph);
            }
        }
        let (w, h) = self.size;
        let root = self.layout.add(None, LKind::Box, Style::px(w as f32, h as f32));
        self.store.set(frame, Value::Frame([0.0, 0.0, w, h]));
        let (pos, alpha) = (self.store.signal(0.0f64), self.store.signal(if first { 1.0f64 } else { 0.0 }));
        let group = self.scene.group(Scene::ROOT, Affine::IDENTITY);
        self.scene.bind(group, move |t, n| {
            let (p, a) = (*t.get(pos), *t.get(alpha));
            n.kind = SKind::Group {
                transform: Affine::translate((p * w, 0.0)),
                clip: None,
                opacity: a.clamp(0.0, 1.0) as f32,
                blur: 0.0,
            };
            n.visible = a > 0.0 && p.abs() < 1.0;
        });
        // The screen's own background, so a sliding screen covers the other.
        // It follows its `fill` or `$bg` when the theme changes.
        let back = self.scene.add(
            group,
            SKind::Rect { rect: RoundedRect::new(0.0, 0.0, w, h, 0.0), fill: Some(bg.into()), border: None },
        );
        let bprops = props.clone();
        self.scene.bind(back, move |t, n| {
            let r: &dyn Read = t;
            let c = bprops.one("fill", r).and_then(|v| v.color()).or_else(|| token(&bprops, "bg", r)).unwrap_or(bg);
            n.kind = SKind::Rect { rect: RoundedRect::new(0.0, 0.0, w, h, 0.0), fill: Some(c.into()), border: None };
        });
        self.screens.push(ScreenState { name: name.to_string(), group, env, root, pos, alpha });
        self.sparent = group;
        // `layer: overlay` elements draw here, above the rest of the screen
        self.overlay = self.scene.group(group, Affine::IDENTITY);
        self.children(&sc.body, &scope, root, frame, &Vis::default(), &b);
        self.scene.raise(self.overlay);
        self.sparent = Scene::ROOT;
        self.laid_out = false;
        self.layout_pass();
        Some(index)
    }

    /// Shows screen `name` (built on first use) with `transition`; input goes
    /// to it at once. Returns false if the files have no such screen.
    pub fn show(&mut self, name: &str, transition: Transition) -> bool {
        let Some(next) = self.add_screen(name) else { return false };
        let prev = self.current;
        if next == prev {
            return true;
        }
        // focus and a scroll drag belong to the screen being left
        self.set_focus(None);
        self.drag = None;
        self.current = next;
        self.hover = None;
        self.press = None;
        self.key_press = false;
        let (old, new) =
            ((self.screens[prev].pos, self.screens[prev].alpha), (self.screens[next].pos, self.screens[next].alpha));
        let now = self.now;
        let ease = AnimEasing::EaseInOut;
        let st = &mut self.store;
        match transition {
            Transition::None => {
                // also ends a transition still running, on any screen
                for (i, sc) in self.screens.iter().enumerate() {
                    self.animator.stop(sc.pos);
                    self.animator.stop(sc.alpha);
                    st.set(sc.pos, 0.0);
                    st.set(sc.alpha, if i == next { 1.0 } else { 0.0 });
                }
            }
            Transition::Fade(d) => {
                st.set(new.0, 0.0);
                self.animator.tween(st, new.1, 1.0, d, ease, now);
                self.animator.tween(st, old.1, 0.0, d, ease, now);
            }
            Transition::Slide(d) | Transition::SlideBack(d) => {
                let dir = if matches!(transition, Transition::Slide(_)) { 1.0 } else { -1.0 };
                st.set(new.0, dir);
                st.set(new.1, 1.0);
                self.animator.tween(st, new.0, 0.0, d, ease, now);
                self.animator.tween(st, old.0, -dir, d, ease, now);
            }
            Transition::Push(d) | Transition::Pop(d) => {
                let push = matches!(transition, Transition::Push(_));
                // the moving page is drawn on top
                self.scene.raise(self.screens[if push { next } else { prev }].group);
                st.set(new.0, if push { 1.0 } else { -PARALLAX });
                // also cancels a pending fade-out from an earlier push
                self.animator.tween(st, new.1, 1.0, 0.0, AnimEasing::Linear, now);
                st.set(new.1, 1.0);
                self.animator.tween(st, new.0, 0.0, d, ease, now);
                self.animator.tween(st, old.0, if push { -PARALLAX } else { 1.0 }, d, ease, now);
                // the covered page stops drawing at the end
                self.animator.tween_after(st, old.1, 0.0, d, 1e-3, AnimEasing::Linear, now);
            }
        }
        true
    }

    /// The name of the screen that takes input.
    pub fn current_screen(&self) -> &str {
        self.screens.get(self.current).map_or("", |s| s.name.as_str())
    }

    /// The env of a screen or component body: its declarations.
    fn env(
        &mut self,
        body: &Block,
        params: HashMap<String, (Expr, Rc<Scope>)>,
        defaults: HashMap<String, Expr>,
        b: &Builder,
    ) -> Env {
        let mut env = empty_env(&mut self.store, b.tokens.clone(), b.clock, b.root);
        env.params = params;
        env.defaults = defaults;
        let tmp = Rc::new(Scope {
            env: Rc::new(empty_env(&mut self.store, b.tokens.clone(), b.clock, b.root)),
            locals: vec![],
            frame: env.pressed,
            parent_frame: env.pressed,
        });
        for item in &body.items {
            match item {
                Item::Decl { kind, name, ty, default } => {
                    let v = match (kind, default) {
                        (DeclKind::Prop, _) | (_, None) => type_default(ty),
                        (_, Some(e)) => eval(e, &tmp, &self.store),
                    };
                    env.decls.insert(name.text.clone(), self.store.signal(v));
                }
                Item::Events(names) => env.events.extend(names.iter().map(|n| n.text.clone())),
                _ => {}
            }
        }
        env
    }

    /// Registers the `prop` bindings of a body (after its env exists).
    fn decl_props(&mut self, body: &Block, scope: &Rc<Scope>) {
        for item in &body.items {
            if let Item::Decl { kind: DeclKind::Prop, name, default: Some(e), .. } = item {
                let anim = body.items.iter().find_map(|i| match i {
                    Item::Animate { prop, timing } if prop.text == name.text => {
                        Some(Anim { timing: timing.clone(), scope: scope.clone(), aux: vec![], template: Value::None })
                    }
                    _ => None,
                });
                self.props.push(PropBind {
                    signal: scope.env.decls[&name.text],
                    expr: e.clone(),
                    scope: scope.clone(),
                    deps: vec![],
                    anim,
                    first: true,
                });
            }
        }
    }

    /// Counts one more built child; false once over [`MAX_BUILT`] (the
    /// build stops and the load fails with a limit error).
    fn budget(&mut self) -> bool {
        self.built += 1;
        if self.built > MAX_BUILT {
            self.build_error.get_or_insert(format!(
                "more than {MAX_BUILT} elements after expanding repeats (nested repeats over lists multiply)"
            ));
            return false;
        }
        true
    }

    fn children(
        &mut self,
        block: &Block,
        scope: &Rc<Scope>,
        lparent: usize,
        pframe: Signal<Value>,
        vis: &Vis,
        b: &Builder,
    ) {
        for item in &block.items {
            let Item::Child(c) = item else { continue };
            match c {
                _ if !self.budget() => return,
                Child::Element { name, arg, block } => {
                    let sc = Rc::new(scope.child(self.store.signal(Value::Frame([0.0; 4])), pframe));
                    let el = element_kind(&name.text);
                    let props = Props::new(own_props(block, &sc));
                    let handlers = own_handlers(block, &sc);
                    let arg = arg.clone().map(|a| (a, sc.clone()));
                    self.element(el, props, arg, handlers, vec![(block, sc)], lparent, vis, b);
                }
                Child::Instance { name, block } => self.instance(&name.text, block, scope, lparent, pframe, vis, b),
                Child::Repeat { var, index, over, block, span } => {
                    let t = Tracker::new(&self.store);
                    let now = eval(over, scope, &t);
                    // a list that can change gets slots shown while `i < count`
                    let changing = !t.into_deps().is_empty();
                    let n = count_of(&now);
                    let slots =
                        if changing { n.max(REPEAT_SLOTS).max(2 * n).min(MAX_REPEAT) } else { n.min(MAX_REPEAT) };
                    for i in 0..slots {
                        let mut locals = scope.locals.clone();
                        let it = if changing {
                            Value::Item(Rc::new(ItemRef { over: over.clone(), scope: scope.clone(), i }))
                        } else {
                            item_of(&now, i)
                        };
                        locals.push((var.text.clone(), it));
                        if let Some(ix) = index {
                            locals.push((ix.text.clone(), Value::Num(i as f64)));
                        }
                        let sc = Rc::new(Scope {
                            env: scope.env.clone(),
                            locals,
                            frame: scope.frame,
                            parent_frame: scope.parent_frame,
                        });
                        let vis = if changing {
                            vis.with(slot_cond(over, i, *span), scope.clone(), true)
                        } else {
                            vis.clone()
                        };
                        self.children(block, &sc, lparent, pframe, &vis, b);
                    }
                }
                Child::If { cond, block, .. } => {
                    self.children(block, scope, lparent, pframe, &vis.with(cond.clone(), scope.clone(), true), b);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn instance(
        &mut self,
        comp: &str,
        block: &Block,
        caller: &Rc<Scope>,
        lparent: usize,
        pframe: Signal<Value>,
        vis: &Vis,
        b: &Builder,
    ) {
        let Some(c) = b.components.get(comp).copied() else { return };
        let frame = self.store.signal(Value::Frame([0.0; 4]));
        let caller_sc = Rc::new(caller.child(frame, pframe));
        let mut params = HashMap::new();
        let mut defaults = HashMap::new();
        for p in &c.params {
            if let Some(d) = &p.default {
                defaults.insert(p.name.text.clone(), d.clone());
            }
        }
        let mut caller_props = vec![];
        for item in &block.items {
            if let Item::Property(p) = item {
                if c.params.iter().any(|q| q.name.text == p.name.text) {
                    if let Some(e) = p.values.first() {
                        params.insert(p.name.text.clone(), (e.clone(), caller_sc.clone()));
                    }
                } else {
                    caller_props.push((p.clone(), caller_sc.clone()));
                }
            }
        }
        let mut env = self.env(&c.body, params, defaults, b);
        if let Some(d) = b.dirs.get(comp) {
            env.dir = d.clone();
        }
        // Typed defaults for parameters nobody gave.
        for p in &c.params {
            if !env.params.contains_key(&p.name.text) && !env.defaults.contains_key(&p.name.text) {
                let e = Expr { kind: default_expr(&p.ty), span: p.name.span };
                env.defaults.insert(p.name.text.clone(), e);
            }
        }
        // `on change` where the component is used runs when it emits `change`
        let (relayed, pointer): (Vec<Handler>, Vec<Handler>) =
            own_handlers(block, &caller_sc).into_iter().partition(|h| env.events.contains(&h.0));
        for (ev, body, sc) in relayed {
            env.relay.entry(ev).or_default().push((body, sc));
        }
        let env = Rc::new(env);
        let sc = Rc::new(Scope { env: env.clone(), locals: vec![], frame, parent_frame: pframe });
        self.decl_props(&c.body, &sc);
        let mut props = own_props(&c.body, &sc);
        props.extend(caller_props);
        let mut handlers = own_handlers(&c.body, &sc);
        handlers.extend(pointer);
        let el = element_kind(&c.base.text);
        self.next_comp = Some(c.name.text.as_str().into());
        self.element(el, Props::new(props), None, handlers, vec![(&c.body, sc), (block, caller_sc)], lparent, vis, b);
    }

    #[allow(clippy::too_many_arguments)]
    fn element(
        &mut self,
        el: El,
        props: Props,
        arg: Option<(Expr, Rc<Scope>)>,
        handlers: Vec<Handler>,
        bodies: Vec<(&Block, Rc<Scope>)>,
        lparent: usize,
        vis: &Vis,
        b: &Builder,
    ) {
        let frame = bodies[0].1.frame;
        let mut props = props;
        self.animated_props(&mut props, &bodies);
        let kind = match el {
            El::Row => LKind::Row,
            El::Column => LKind::Column,
            El::Grid => {
                let n = props.one("columns", &self.store).map_or(1.0, |v| v.num());
                LKind::Grid { columns: n.max(1.0) as u16 }
            }
            El::Text => LKind::Text(TextStyle::default()),
            _ => LKind::Box,
        };
        let node = self.layout.add(Some(lparent), kind, Style::default());
        let conds = vis.layout.clone();
        self.lbinds.push(LBind {
            node,
            el,
            props: props.clone(),
            arg: arg.clone(),
            frame,
            deps: vec![],
            conds,
            gone: false,
            parent: lparent,
            comp: self.next_comp.take(),
            overlay: false,
        });
        let li = self.lbinds.len() - 1;
        let mut vis = match props.get("visible") {
            Some((p, sc)) if !p.values.is_empty() => vis.with(p.values[0].clone(), sc.clone(), false),
            _ => vis.clone(),
        };
        if let Some((p, sc)) = props.get("input").filter(|(p, _)| !p.values.is_empty()) {
            let mut hit = vis.hit.as_ref().clone();
            hit.push((p.values[0].clone(), sc.clone()));
            vis.hit = Rc::new(hit);
        }
        let saved = (self.sparent, self.in_overlay);
        let overlay =
            props.one("layer", &self.store).and_then(|v| v.word().map(str::to_string)).as_deref() == Some("overlay");
        let clips_before_overlay = self.clips.clone();
        if overlay {
            self.clips = Rc::default();
            // above everything, outside the parents' groups: their `if`
            // conditions still hold (a presence group above drops them from `draw`)
            self.sparent = self.overlay;
            self.in_overlay = true;
            let mut draw = vis.draw.as_ref().clone();
            draw.extend(vis.layout.iter().cloned());
            vis.draw = Rc::new(draw);
            for &z in &self.open_zones {
                self.zones[z].boxes.push((frame, vis.hit.clone()));
            }
        }
        self.lbinds[li].overlay = self.in_overlay;
        self.group(el, &props, frame, &mut vis);
        let field = match (el, arg) {
            (El::Field, Some(text)) => Some(self.paint_field(&props, text, frame, &vis.draw)),
            (_, arg) => {
                self.paint(el, &props, arg, frame, &vis.draw);
                None
            }
        };
        let focusable = props
            .get("focusable")
            .filter(|(p, _)| !p.values.is_empty())
            .map(|(p, sc)| (p.values[0].clone(), sc.clone()));
        let keep_focus = props
            .get("keep_focus")
            .filter(|(p, _)| !p.values.is_empty())
            .map(|(p, sc)| (p.values[0].clone(), sc.clone()));
        let hold =
            props.get("hold").filter(|(p, _)| !p.values.is_empty()).map(|(p, sc)| (p.values[0].clone(), sc.clone()));
        // `input: ..` written out also makes an element without handlers hoverable
        let input = props.get("input").is_some();
        let outside = handlers.iter().any(|h| h.0 == "outside");
        let content = self.sparent;
        if !handlers.is_empty()
            || focusable.is_some()
            || keep_focus.is_some()
            || field.is_some()
            || input
            || el == El::Scroll
        {
            self.targets.push(Target {
                screen: self.building,
                frame,
                vis: vis.hit.clone(),
                env: bodies[0].1.env.clone(),
                handlers,
                focusable,
                keep_focus,
                hold,
                overlay: self.in_overlay,
                clips: self.clips.clone(),
                field,
            });
        }
        if outside {
            self.zones.push(Zone { target: self.targets.len() - 1, boxes: vec![(frame, vis.hit.clone())] });
            self.open_zones.push(self.zones.len() - 1);
        }
        let own_target = self.targets.len().checked_sub(1);
        let clips = self.clips.clone();
        if el == El::Scroll {
            let mut c = clips.as_ref().clone();
            c.push(frame);
            self.clips = Rc::new(c);
        }
        for (block, sc) in bodies {
            self.children(block, &sc, node, frame, &vis, b);
        }
        if el == El::Scroll {
            self.add_scroll(&props, own_target.unwrap_or(0), node, frame, content, &vis);
        }
        self.clips = clips;
        if outside {
            self.open_zones.pop();
        }
        (self.sparent, self.in_overlay) = saved;
        self.clips = clips_before_overlay;
    }

    /// Element properties named by `animate` in the element's bodies are read
    /// through an animated binding.
    fn animated_props(&mut self, props: &mut Props, bodies: &[(&Block, Rc<Scope>)]) {
        for (block, sc) in bodies {
            for item in &block.items {
                let Item::Animate { prop, timing } = item else { continue };
                if sc.env.decls.contains_key(&prop.text) || props.anim.iter().any(|(n, _)| *n == prop.text) {
                    continue;
                }
                let Some((p, psc)) = props.get(&prop.text).cloned() else { continue };
                let signal = self.store.signal(Value::None);
                self.props.push(PropBind {
                    signal,
                    expr: Expr { kind: glidepane_lang::ast::ExprKind::List(p.values.clone()), span: p.name.span },
                    scope: psc,
                    deps: vec![],
                    anim: Some(Anim { timing: timing.clone(), scope: sc.clone(), aux: vec![], template: Value::None }),
                    first: true,
                });
                props.anim.push((prop.text.clone(), signal));
            }
        }
    }

    /// A scene group for `enter`/`leave` or group effects; new drawing of the
    /// element goes under it.
    fn group(&mut self, el: El, props: &Props, frame: Signal<Value>, vis: &mut Vis) {
        let words = |n: &str| props.values(n, &self.store).map(|v| effects(&v)).unwrap_or_default();
        let (enter, leave) = (Rc::new(words("enter")), Rc::new(words("leave")));
        let presence = !enter.is_empty() || !leave.is_empty();
        let scroll = el == El::Scroll;
        let effect = scroll
            || el == El::Group && ["opacity", "clip", "rotate", "scale", "blur"].iter().any(|n| props.get(n).is_some());
        if !presence && !effect {
            return;
        }
        let ps = presence.then(|| {
            let pr = Presence {
                p: self.store.signal(0.0f64),
                shown: self.store.signal(Value::Bool(false)),
                conds: vis.draw.clone(),
                deps: vec![],
                first: true,
                enter: enter.clone(),
                leave: leave.clone(),
            };
            let s = (pr.p, pr.shown);
            self.presences.push(pr);
            s
        });
        if presence {
            vis.draw = Rc::default();
        }
        let gprops = props.clone();
        let id = self.scene.group(self.sparent, Affine::IDENTITY);
        self.scene.bind(id, move |t, n| {
            let r: &dyn Read = t;
            let f = frame_of(&r.read(frame));
            let c = f.center();
            let mut opacity = 1.0;
            let mut transform = Affine::IDENTITY;
            let mut clip = None;
            let mut blur = 0.0;
            if effect {
                // `blur: r` is a blur radius like CSS; vello takes the standard deviation (r / 2).
                blur = gprops.one("blur", r).map_or(0.0, |v| (v.num() / 2.0).max(0.0) as f32);
                opacity = gprops.one("opacity", r).map_or(1.0, |v| v.num().clamp(0.0, 1.0));
                let o = gprops
                    .values("origin", r)
                    .filter(|v| v.len() >= 2)
                    .map_or(c, |v| Point::new(f.x0 + v[0].num(), f.y0 + v[1].num()));
                let rot = gprops.one("rotate", r).map_or(0.0, |v| v.num());
                let sc = gprops.one("scale", r).map_or(1.0, |v| v.num());
                transform = Affine::translate(o.to_vec2())
                    * Affine::rotate(rot.to_radians())
                    * Affine::scale(sc)
                    * Affine::translate(-o.to_vec2());
                if scroll || gprops.one("clip", r).is_some_and(|v| v.truthy()) {
                    clip = Some(RoundedRect::from_rect(f, 0.0));
                }
            }
            let mut shown = true;
            if let Some((p, s)) = ps {
                let (p, target) = (*t.get(p), r.read(s).truthy());
                let (o, (dx, dy), k) = presence_state(p, target, &enter, &leave);
                opacity *= o;
                transform = Affine::translate((dx, dy))
                    * Affine::translate(c.to_vec2())
                    * Affine::scale(k)
                    * Affine::translate(-c.to_vec2())
                    * transform;
                shown = target || p > 0.0;
            }
            n.kind = SKind::Group { transform, clip, opacity: opacity as f32, blur };
            n.visible = shown && opacity > 0.0;
        });
        self.sparent = id;
    }

    /// Starts `enter` / `leave` when an element's conditions change.
    fn presence_pass(&mut self) {
        for pr in &mut self.presences {
            if !pr.first && !stale(&self.store, &pr.deps) {
                continue;
            }
            let t = Tracker::new(&self.store);
            let target = visible(&pr.conds, &t);
            pr.deps = t.into_deps();
            if std::mem::replace(&mut pr.first, false) {
                self.store.set(pr.p, if target { 1.0 } else { 0.0 });
                self.store.set(pr.shown, Value::Bool(target));
                continue;
            }
            if self.store.get(pr.shown).truthy() == target {
                continue;
            }
            self.store.set(pr.shown, Value::Bool(target));
            let effects = if target { &pr.enter } else { &pr.leave };
            let d = effects.iter().map(Effect::duration).fold(0.0, f64::max);
            let delay = delay_of(effects);
            let to = if target { 1.0 } else { 0.0 };
            if d == 0.0 && delay == 0.0 {
                self.store.set(pr.p, to);
            } else {
                self.animator.tween_after(&self.store, pr.p, to, delay, d.max(1e-3), AnimEasing::Linear, self.now);
            }
        }
    }

    /// Registers a `scroll` (`target`: its own) and draws its thumb
    /// above its children, in its clip group `content`.
    fn add_scroll(
        &mut self,
        props: &Props,
        target: usize,
        node: usize,
        frame: Signal<Value>,
        content: NodeId,
        vis: &Vis,
    ) {
        let vertical =
            props.one("axis", &self.store).and_then(|v| v.word().map(str::to_string)).as_deref() != Some("horizontal");
        let s = ScrollState {
            target,
            node,
            vertical,
            off: self.store.signal(Value::Num(0.0)),
            max: 0.0,
            vel: 0.0,
            thumb: self.store.signal(0.0f64),
        };
        if props.one("thumb", &self.store).is_none_or(|v| v.truthy()) {
            let (off, thumb, maxs) = (s.off, s.thumb, self.store.signal(Value::Num(0.0)));
            self.scroll_max.push(maxs);
            let draw = vis.draw.clone();
            let tprops = props.clone();
            let placeholder = SKind::Rect { rect: RoundedRect::new(0.0, 0.0, 0.0, 0.0, 0.0), fill: None, border: None };
            let id = self.scene.add(content, placeholder);
            self.scene.bind(id, move |t, n| {
                let r: &dyn Read = t;
                let f = frame_of(&r.read(frame));
                let (o, max, a) = (r.read(off).num(), r.read(maxs).num(), *t.get(thumb));
                let (len, pos) = if vertical { (f.height(), f.y0) } else { (f.width(), f.x0) };
                let size = (len * len / (len + max)).max(24.0).min(len);
                let at = pos + 2.0 + if max > 0.0 { o / max * (len - 4.0 - size) } else { 0.0 };
                let rect = if vertical {
                    Rect::new(f.x1 - 6.0, at, f.x1 - 2.0, at + size)
                } else {
                    Rect::new(at, f.y1 - 6.0, at + size, f.y1 - 2.0)
                };
                let color = token(&tprops, "dim", r).unwrap_or(Color::rgb(128, 128, 128));
                let c = color.with_alpha((a.clamp(0.0, 1.0) * 200.0) as u8);
                n.kind =
                    SKind::Rect { rect: RoundedRect::from_rect(rect, 2.0), fill: Some(Paint::Solid(c)), border: None };
                n.visible = max > 0.0 && a > 0.0 && visible(&draw, r);
            });
        } else {
            self.scroll_max.push(self.store.signal(Value::Num(0.0)));
        }
        self.scrolls.push(s);
    }

    /// Scrolls `si` to `to` (clamped); shows the thumb, runs `on change`.
    fn set_scroll(&mut self, si: usize, to: f64) {
        let s = &self.scrolls[si];
        let to = to.clamp(0.0, s.max);
        if *self.store.get(s.off) == Value::Num(to) {
            return;
        }
        let (off, thumb, node, vertical, target) = (s.off, s.thumb, s.node, s.vertical, s.target);
        self.store.set(off, Value::Num(to));
        let (x, y) = if vertical { (0.0, to as f32) } else { (to as f32, 0.0) };
        self.layout.set_scroll(node, x, y);
        self.replace = true;
        self.animator.tween(&self.store, thumb, 1.0, 0.0, AnimEasing::Linear, self.now);
        self.store.set(thumb, 1.0);
        self.animator.tween_after(&self.store, thumb, 0.0, 700.0, 300.0, AnimEasing::Linear, self.now);
        let max = self.scrolls[si].max;
        let ev = Value::Record(Rc::new(vec![("value".into(), Value::Num(to)), ("max".into(), Value::Num(max))]));
        self.run_with(target, "change", ev);
    }

    /// The innermost scroll of the shown screen under (x, y).
    fn scroll_at(&self, x: f64, y: f64) -> Option<usize> {
        (0..self.scrolls.len()).rev().find(|&i| {
            let t = &self.targets[self.scrolls[i].target];
            t.screen == self.current && self.target_at(t, x, y)
        })
    }

    /// Mouse wheel (or touchpad) at (x, y): scrolls the scroll under it by
    /// (dx, dy) pixels (positive: towards the end).
    pub fn wheel(&mut self, x: f64, y: f64, dx: f64, dy: f64) {
        if let Some(si) = self.scroll_at(x, y) {
            let s = &mut self.scrolls[si];
            s.vel = 0.0;
            let d = if s.vertical {
                dy
            } else if dx != 0.0 {
                dx
            } else {
                dy
            };
            let now = self.store.get(s.off).num();
            self.set_scroll(si, now + d);
            self.dispatch();
        }
    }

    /// Where scroll `si` is (pixels from the start) and how far it can go.
    pub fn scroll_offset(&self, si: usize) -> Option<(f64, f64)> {
        self.scrolls.get(si).map(|s| (self.store.get(s.off).num(), s.max))
    }

    /// The scene nodes of a `field` (selection, text or placeholder, caret,
    /// clipped to its box). Returns its index in `fields`.
    fn paint_field(&mut self, props: &Props, text: (Expr, Rc<Scope>), frame: Signal<Value>, vis: &Conds) -> usize {
        let fb = Rc::new(FieldBind {
            text,
            props: props.clone(),
            frame,
            caret: self.store.signal(Value::Num(0.0)),
            anchor: self.store.signal(Value::Num(0.0)),
            focus: self.store.signal(Value::Bool(false)),
        });
        let clip = self.scene.group(self.sparent, Affine::IDENTITY);
        let v = vis.clone();
        self.scene.bind(clip, move |t, n| {
            let r: &dyn Read = t;
            let f = frame_of(&r.read(frame));
            n.kind = SKind::Group {
                transform: Affine::IDENTITY,
                clip: Some(RoundedRect::from_rect(f, 0.0)),
                opacity: 1.0,
                blur: 0.0,
            };
            n.visible = visible(&v, r);
        });
        let placeholder = SKind::Rect { rect: RoundedRect::new(0.0, 0.0, 0.0, 0.0, 0.0), fill: None, border: None };
        for part in 0..3 {
            let (fb, fonts, props) = (fb.clone(), self.fonts.clone(), props.clone());
            let id = self.scene.add(clip, placeholder.clone());
            self.scene.bind(id, move |t, n| {
                let r: &dyn Read = t;
                let f = frame_of(&r.read(frame));
                let g = field_geom(&fonts, &fb, r);
                let focused = r.read(fb.focus).truthy();
                let x0 = f.x0 - g.off;
                match part {
                    0 => {
                        let c = props.one("selection", r).and_then(|v| v.color()).unwrap_or_else(|| {
                            token(&props, "accent", r).unwrap_or(Color::rgb(80, 160, 255)).with_alpha(89)
                        });
                        let rect = Rect::new(x0 + g.cx.min(g.ax), g.y, x0 + g.cx.max(g.ax), g.y + g.th);
                        n.kind = SKind::Rect {
                            rect: RoundedRect::from_rect(rect, 2.0),
                            fill: Some(Paint::Solid(c)),
                            border: None,
                        };
                        n.visible = focused && g.cx != g.ax;
                    }
                    1 => {
                        let empty = g.text.is_empty();
                        let text = if empty {
                            props.one("placeholder", r).map(|v| v.text()).unwrap_or_default()
                        } else {
                            g.text
                        };
                        let color = if empty {
                            token(&props, "dim", r)
                        } else {
                            props.one("color", r).and_then(|v| v.color()).or_else(|| token(&props, "text", r))
                        };
                        let width = fonts.borrow_mut().advance(&text, g.size, g.weight) as f64 + 1.0;
                        n.kind = SKind::Text {
                            text,
                            origin: Point::new(x0, g.y),
                            width,
                            size: g.size,
                            weight: g.weight,
                            color: color.unwrap_or(Color::rgb(255, 255, 255)),
                            align: Align::Start,
                            lines: 1,
                        };
                    }
                    _ => {
                        let c = props
                            .one("caret", r)
                            .and_then(|v| v.color())
                            .or_else(|| token(&props, "accent", r))
                            .unwrap_or(Color::rgb(80, 160, 255));
                        let x = (x0 + g.cx).round();
                        n.kind = SKind::Rect {
                            rect: RoundedRect::new(x - 1.0, g.y, x + 1.0, g.y + g.th, 0.0),
                            fill: Some(Paint::Solid(c)),
                            border: None,
                        };
                        n.visible = focused;
                    }
                }
            });
        }
        self.fields.push(fb);
        self.fields.len() - 1
    }

    /// Adds the scene node of a rect, text or path.
    fn paint(&mut self, el: El, props: &Props, arg: Option<(Expr, Rc<Scope>)>, frame: Signal<Value>, vis: &Conds) {
        let placeholder = SKind::Rect { rect: RoundedRect::new(0.0, 0.0, 0.0, 0.0, 0.0), fill: None, border: None };
        let props = props.clone();
        let vis = vis.clone();
        match el {
            El::Rect => {
                if props.get("shadow").is_some() {
                    let (sp, vis) = (props.clone(), vis.clone());
                    let id = self.scene.add(self.sparent, placeholder.clone());
                    self.scene.bind(id, move |t, n| {
                        let r: &dyn Read = t;
                        let f = frame_of(&r.read(frame));
                        let radius = sp.one("radius", r).map_or(0.0, |v| v.num());
                        // shadow: dx dy blur color (blur radius as in CSS: standard deviation r / 2)
                        let v = sp.values("shadow", r).unwrap_or_default();
                        let n_at = |i: usize| v.get(i).map_or(0.0, Value::num);
                        let color = v.get(3).and_then(Value::color).unwrap_or(Color::rgba(0, 0, 0, 0));
                        let rect = RoundedRect::from_rect(f + crate::core::kurbo::Vec2::new(n_at(0), n_at(1)), radius);
                        n.kind = SKind::Shadow { rect, blur: (n_at(2) / 2.0).max(0.0), color };
                        n.visible = visible(&vis, r) && color.a > 0;
                    });
                }
                let id = self.scene.add(self.sparent, placeholder);
                self.scene.bind(id, move |t, n| {
                    let r: &dyn Read = t;
                    let f = frame_of(&r.read(frame));
                    let radius = props.one("radius", r).map_or(0.0, |v| v.num());
                    let fill = props.one("fill", r).and_then(|v| paint_of(&v, f));
                    let border = props.values("border", r).and_then(|v| {
                        let w = v.first()?.num();
                        let c = v.get(1).and_then(Value::color)?;
                        (w > 0.0 && c.a > 0).then_some((w, c))
                    });
                    n.kind = SKind::Rect { rect: RoundedRect::from_rect(f, radius), fill, border };
                    n.visible = visible(&vis, r);
                });
            }
            El::Path => {
                let id = self.scene.add(self.sparent, placeholder);
                self.scene.bind(id, move |t, n| {
                    let r: &dyn Read = t;
                    let f = frame_of(&r.read(frame));
                    let mut path = match props.one("d", r) {
                        Some(Value::Path(p)) => p.as_ref().clone(),
                        _ => Default::default(),
                    };
                    path.apply_affine(Affine::translate((f.x0, f.y0)));
                    let fill = props.one("fill", r).and_then(|v| paint_of(&v, f));
                    let stroke = props.values("stroke", r).and_then(|v| {
                        let width = v.first()?.num();
                        let color = v.get(1).and_then(Value::color)?;
                        let round = v.get(2).and_then(Value::word) == Some("round");
                        Some(StrokeStyle { width, color, round })
                    });
                    n.kind = SKind::Path { path, fill, stroke };
                    n.visible = visible(&vis, r);
                });
            }
            El::Text => {
                let id = self.scene.add(self.sparent, placeholder);
                let fonts = self.fonts.clone();
                self.scene.bind(id, move |t, n| {
                    let r: &dyn Read = t;
                    let f = frame_of(&r.read(frame));
                    let ts = text_style(&props, &arg, r);
                    let color = props
                        .one("color", r)
                        .and_then(|v| v.color())
                        .or_else(|| token(&props, "text", r))
                        .unwrap_or(Color::rgb(255, 255, 255));
                    let al = props.values("align", r).unwrap_or_default();
                    let word = |i: usize| al.get(i).and_then(Value::word).unwrap_or("start").to_string();
                    let align = match word(0).as_str() {
                        "center" => Align::Center,
                        "end" => Align::End,
                        _ => Align::Start,
                    };
                    let wrap_w = ts.wrap.then_some(f.width() as f32 + 0.5);
                    let th = fonts.borrow_mut().measure(&ts.text, wrap_w, ts.size, ts.weight, ts.lines).1 as f64;
                    let y = match word(1).as_str() {
                        "center" => f.y0 + (f.height() - th) / 2.0,
                        "bottom" | "end" => f.y1 - th,
                        _ => f.y0,
                    };
                    // Wrapped text keeps `lines` lines (all when unset); other text one.
                    let keep = if ts.wrap { ts.lines.unwrap_or(u32::MAX) } else { 1 };
                    let text = fonts.borrow_mut().fit(&ts.text, f.width() as f32 + 0.5, ts.size, ts.weight, keep);
                    let lines = if ts.wrap || text.contains('\n') {
                        fonts.borrow_mut().measure(&text, Some(f.width() as f32 + 0.5), ts.size, ts.weight, None).2
                            as u32
                    } else {
                        1
                    };
                    n.kind = SKind::Text {
                        text,
                        origin: Point::new(f.x0, y),
                        width: f.width(),
                        size: ts.size,
                        weight: ts.weight,
                        color,
                        align,
                        lines,
                    };
                    n.visible = visible(&vis, r);
                });
            }
            El::Image => {
                // a clipping group (for `fit: cover`) holding the picture
                let none = SKind::Group { transform: Affine::IDENTITY, clip: None, opacity: 1.0, blur: 0.0 };
                let gid = self.scene.add(self.sparent, none);
                self.scene.bind(gid, move |t, n| {
                    let f = frame_of(&t.read(frame));
                    n.kind = SKind::Group {
                        transform: Affine::IDENTITY,
                        clip: Some(RoundedRect::from_rect(f, 0.0)),
                        opacity: 1.0,
                        blur: 0.0,
                    };
                });
                let id = self.scene.add(gid, placeholder.clone());
                let images = self.images.clone();
                self.scene.bind(id, move |t, n| {
                    let r: &dyn Read = t;
                    let f = frame_of(&r.read(frame));
                    let Some(img) = image_of(&images, &arg, r) else {
                        n.kind = placeholder.clone();
                        n.visible = false;
                        return;
                    };
                    let (iw, ih) = (img.0.width as f64, img.0.height as f64);
                    let fit = props.one("fit", r);
                    let rect = match fit.as_ref().and_then(Value::word) {
                        Some("fill") => f,
                        word => {
                            let (kx, ky) = (f.width() / iw, f.height() / ih);
                            let k = if word == Some("cover") { kx.max(ky) } else { kx.min(ky) };
                            let (w, h) = (iw * k, ih * k);
                            let (x, y) = (f.x0 + (f.width() - w) / 2.0, f.y0 + (f.height() - h) / 2.0);
                            Rect::new(x, y, x + w, y + h)
                        }
                    };
                    n.kind = SKind::Image { rect, image: img };
                    n.visible = visible(&vis, r);
                });
            }
            _ => {}
        }
    }

    /// Re-evaluates stale `prop` bindings. Returns whether any value changed.
    fn prop_pass(&mut self) -> bool {
        let mut changed = false;
        for i in 0..self.props.len() {
            let p = &self.props[i];
            if !p.first && !stale(&self.store, &p.deps) {
                continue;
            }
            let t = Tracker::new(&self.store);
            let v = eval(&p.expr, &p.scope, &t);
            let deps = t.into_deps();
            let p = &mut self.props[i];
            p.deps = deps;
            let first = std::mem::replace(&mut p.first, false);
            let (store, animator, now) = (&mut self.store, &mut self.animator, self.now);
            let mut snap = true;
            if let Some(a) = &mut p.anim {
                let nums = flatten(&v);
                while a.aux.len() < nums.len() {
                    a.aux.push(store.signal(0.0f64));
                }
                snap = first || self.theme_frame || instant(&a.timing, &a.scope, store) || !same_shape(&a.template, &v);
                for (s, n) in a.aux.iter().zip(&nums) {
                    if snap {
                        animator.tween(store, *s, *n, 0.0, AnimEasing::Linear, now);
                        store.set(*s, *n);
                    } else {
                        start_anim(animator, store, *s, *n, &a.timing, &a.scope, now);
                    }
                }
                a.template = v.clone();
            }
            if snap && *store.get(p.signal) != v {
                store.set(p.signal, v);
                changed = true;
            }
        }
        changed
    }

    /// Updates styles from their bindings, lays out and writes frame signals.
    /// Returns whether a frame changed.
    fn layout_pass(&mut self) -> bool {
        let mut restyled = !self.laid_out;
        for i in 0..self.lbinds.len() {
            let l = &self.lbinds[i];
            if self.laid_out && !stale(&self.store, &l.deps) {
                continue;
            }
            let t = Tracker::new(&self.store);
            let (mut style, text) = style_of(l, &t);
            style.gone = !visible(&l.conds, &t);
            if l.el == El::Image && (style.w == Dim::Auto || style.h == Dim::Auto) {
                // natural size: the picture's (screen units = pixels)
                let (iw, ih) =
                    image_of(&self.images, &l.arg, &t).map_or((0.0, 0.0), |i| (i.0.width as f32, i.0.height as f32));
                if style.w == Dim::Auto {
                    style.w = Dim::Px(iw);
                }
                if style.h == Dim::Auto {
                    style.h = Dim::Px(ih);
                }
            }
            let deps = t.into_deps();
            let node = l.node;
            self.lbinds[i].deps = deps;
            self.lbinds[i].gone = style.gone;
            self.layout.set_style(node, style);
            if let Some(ts) = text {
                self.layout.set_text_style(node, ts);
            }
            restyled = true;
        }
        self.laid_out = true;
        if !restyled && !self.replace {
            return false;
        }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        if restyled {
            let mut fonts = self.fonts.borrow_mut();
            let mut m = crate::measure_with(&mut fonts);
            for sc in &self.screens {
                self.layout.compute(sc.root, w, h, &mut m);
            }
        } else {
            for sc in &self.screens {
                self.layout.replace(sc.root);
            }
        }
        self.replace = false;
        for (si, s) in self.scrolls.iter_mut().enumerate() {
            let f = self.layout.frame(s.node);
            let c = self.layout.content(s.node);
            s.max = (if s.vertical { c.1 - f.h } else { c.0 - f.w }).max(0.0) as f64;
            if *self.store.get(self.scroll_max[si]) != Value::Num(s.max) {
                self.store.set(self.scroll_max[si], Value::Num(s.max));
            }
        }
        // content that shrank: the offset comes back inside the new range
        for si in 0..self.scrolls.len() {
            let off = self.store.get(self.scrolls[si].off).num();
            if off > self.scrolls[si].max {
                self.set_scroll(si, off);
            }
        }
        let mut changed = false;
        // an element out of the layout keeps its last box (for `leave`)
        for l in self.lbinds.iter().filter(|l| !l.gone) {
            let f = self.layout.frame(l.node);
            let v = Value::Frame([f.x as f64, f.y as f64, f.w as f64, f.h as f64]);
            if *self.store.get(l.frame) != v {
                self.store.set(l.frame, v);
                changed = true;
            }
        }
        changed
    }

    /// Advances to `now_ms`: animations, bindings, layout. Returns the damage.
    pub fn frame(&mut self, now_ms: f64) -> Vec<IRect> {
        self.now = now_ms;
        self.store.set(self.clock, Value::Num(now_ms));
        self.hold_check();
        self.run_timers(now_ms);
        let dt = (now_ms - self.last_frame).max(0.0);
        self.last_frame = now_ms;
        for si in 0..self.scrolls.len() {
            let s = &mut self.scrolls[si];
            if s.vel == 0.0 || dt == 0.0 {
                continue;
            }
            // decelerates like a flick on a phone (time constant 325 ms)
            let k = (-dt / 325.0).exp();
            let moved = s.vel * 325.0 * (1.0 - k);
            s.vel *= k;
            let to = self.store.get(s.off).num() + moved;
            if s.vel.abs() < 0.02 || to <= 0.0 || to >= s.max {
                s.vel = 0.0;
            }
            self.set_scroll(si, to);
        }
        self.theme_step(now_ms);
        // Animated values change only while the Animator has motions.
        let moving = self.animator.is_active();
        self.animator.tick(&mut self.store, now_ms);
        for p in self.props.iter().filter(|_| moving) {
            if let Some(a) = &p.anim {
                let mut nums = a.aux.iter().map(|s| *self.store.get(*s));
                let v = unflatten(&a.template, &mut nums);
                if *self.store.get(p.signal) != v {
                    self.store.set(p.signal, v);
                }
            }
        }
        for _ in 0..4 {
            self.presence_pass();
            let a = self.prop_pass();
            let b = self.layout_pass();
            if !a && !b {
                break;
            }
        }
        self.theme_frame = false;
        self.scene.update(&self.store);
        let damage = self.scene.take_damage(4);
        if std::mem::take(&mut self.repaint) {
            return vec![IRect { x: 0, y: 0, w: self.scene.width, h: self.scene.height }];
        }
        damage
    }

    /// The screen's size in its own units (the scene is this times
    /// [`Ui::scale`] in pixels).
    pub fn size(&self) -> (f64, f64) {
        self.size
    }

    /// The drawing scale.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// Pixel size of the screen at scale `k`.
    fn pixels(&self, k: f64) -> (u32, u32) {
        ((self.size.0 * k).round().max(1.0) as u32, (self.size.1 * k).round().max(1.0) as u32)
    }

    /// Draws the screen `k` times its size (a larger display).
    /// Layout, `root.w`, lints and [`Ui::pointer`] stay in screen units.
    /// Refused (false) outside 1/16..16 or past the pixel limit.
    pub fn set_scale(&mut self, k: f64) -> bool {
        let (pw, ph) = self.pixels(k);
        if !(k.is_finite() && (1.0 / 16.0..=16.0).contains(&k))
            || pw as f64 > MAX_SIDE
            || ph as f64 > MAX_SIDE
            || pw as f64 * ph as f64 > MAX_PIXELS
        {
            return false;
        }
        self.scale = k;
        self.scene.set_root(Affine::scale(k), pw, ph);
        self.repaint = true;
        true
    }

    /// Whether the first screen takes the display's size (`size: fill`).
    /// Sets app image `name`: `image "@name"` elements show it, and only
    /// what they cover is redrawn on the next frame. A camera or a video
    /// decoder in the app calls this per frame. False (and
    /// nothing changes) when it is empty, over 16 megapixels or a new name
    /// past [`MAX_APP_IMAGES`].
    pub fn set_image(&mut self, name: &str, image: crate::render::Pixmap) -> bool {
        self.images.borrow_mut().set(&mut self.store, name, image)
    }

    pub fn fills(&self) -> bool {
        self.fills
    }

    /// The display's size in screen units, for a `size: fill` screen: such a
    /// screen is built again at that size (as a reload does: `in` and `out`
    /// values, the theme and the current screen are kept). Other screens
    /// keep their size. Errors as [`Ui::reload`].
    pub fn set_display(&mut self, w: f64, h: f64) -> Result<(), Vec<Error>> {
        let (w, h) = (w.floor(), h.floor());
        self.display = Some((w, h));
        if !self.fills || self.size == (w, h) {
            return Ok(());
        }
        self.reload(0.0).map(|_| ())
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Names of the themes of the loaded files, in file order.
    pub fn themes(&self) -> Vec<String> {
        self.themes.iter().map(|t| t.0.clone()).collect()
    }

    /// The active theme (None: the files define no theme).
    pub fn theme(&self) -> Option<&str> {
        self.themes.get(self.theme).map(|t| t.0.as_str())
    }

    /// Makes theme `name` active. Colour tokens move to their new values in
    /// `ms` (linear, from the next frame); other tokens change at once.
    /// Returns false for an unknown theme.
    pub fn set_theme(&mut self, name: &str, ms: f64) -> bool {
        let Some(i) = self.themes.iter().position(|t| t.0 == name) else {
            return false;
        };
        self.theme = i;
        self.theme_frame = true;
        let mut from = vec![];
        for (k, to) in &self.themes[i].1 {
            let Some(&sig) = self.tokens.get(k) else { continue };
            match (self.store.get(sig).color(), to.color()) {
                (Some(a), Some(b)) if ms > 0.0 && a != b => from.push((sig, a, b)),
                _ => self.store.set(sig, to.clone()),
            }
        }
        self.theme_anim = (!from.is_empty()).then_some(ThemeAnim { from, start: f64::NAN, ms });
        self.update_background();
        true
    }

    /// The names of the strings tables (translations), in file order.
    pub fn strings_tables(&self) -> Vec<String> {
        self.strings.iter().map(|t| t.0.clone()).collect()
    }

    /// The active strings table (None: the files define none).
    pub fn strings(&self) -> Option<&str> {
        self.strings.get(self.strings_on).map(|t| t.0.as_str())
    }

    /// Makes strings table `name` active: every `$key` of it changes at
    /// once. Returns false for an unknown table.
    pub fn set_strings(&mut self, name: &str) -> bool {
        let Some(i) = self.strings.iter().position(|t| t.0 == name) else {
            return false;
        };
        self.strings_on = i;
        for (k, v) in &self.strings[i].1 {
            if let Some(&sig) = self.tokens.get(k) {
                self.store.set(sig, v.clone());
            }
        }
        true
    }

    /// Moves the colour tokens of a theme switch to time `now`.
    fn theme_step(&mut self, now: f64) {
        let Some(a) = &mut self.theme_anim else { return };
        self.theme_frame = true;
        if a.start.is_nan() {
            a.start = now;
        }
        let t = ((now - a.start) / a.ms).clamp(0.0, 1.0);
        for &(sig, c0, c1) in &a.from {
            self.store.set(sig, Value::Color(c0.mix(c1, t)));
        }
        if t >= 1.0 {
            self.theme_anim = None;
        }
        self.update_background();
    }

    /// The scene background follows the first screen's `fill` or `$bg`.
    fn update_background(&mut self) {
        let Some(p) = &self.bg_props else { return };
        let bg = p
            .one("fill", &self.store)
            .and_then(|v| v.color())
            .or_else(|| self.tokens.get("bg").and_then(|s| self.store.get(*s).color()));
        if let Some(bg) = bg.map(|c| c.with_alpha(255))
            && bg != self.scene.background
        {
            self.scene.background = bg;
            self.scene.damage_all();
        }
    }

    /// Sets an `in` (or `out`) value of the screen. Unknown names are ignored
    /// and return false.
    /// Every built screen that declares `name` gets the value.
    pub fn set(&mut self, name: &str, v: impl Into<Value>) -> bool {
        let v = v.into();
        let mut found = false;
        for sc in &self.screens {
            if let Some(s) = sc.env.decls.get(name) {
                self.store.set(*s, v.clone());
                found = true;
            }
        }
        found
    }

    /// Reads a declared value of the current screen (or another built one).
    pub fn get(&self, name: &str) -> Option<Value> {
        let order = std::iter::once(self.current).chain(0..self.screens.len());
        order.filter_map(|i| self.screens.get(i)?.env.decls.get(name)).next().map(|s| self.store.get(*s).clone())
    }

    /// Calls `f` when the screen emits `event`.
    pub fn on(&mut self, event: &str, f: impl FnMut(&mut Ui) + 'static) {
        self.callbacks.entry(event.to_string()).or_default().push(Box::new(f));
    }

    /// Calls `f(ui, now_ms)` every `ms` of frame time, from `frame` (the
    /// first time `ms` after the first frame it sees): the app's own work,
    /// such as reading a device or a simulation, with the same timing in a
    /// window, on DRM/KMS and in tests. A frame that comes late
    /// runs it once, not once per missed interval. `ms` is at least 1.
    pub fn every(&mut self, ms: f64, f: impl FnMut(&mut Ui, f64) + 'static) {
        self.timers.push((ms.max(1.0), f64::NAN, Box::new(f)));
    }

    fn run_timers(&mut self, now: f64) {
        if self.timers.is_empty() {
            return;
        }
        let mut timers = std::mem::take(&mut self.timers);
        for (ms, next, f) in timers.iter_mut() {
            if next.is_nan() {
                *next = now + *ms;
            } else if now >= *next {
                *next += *ms;
                if *next <= now {
                    *next = now + *ms;
                }
                f(self, now);
            }
        }
        timers.append(&mut self.timers);
        self.timers = timers;
        self.dispatch();
    }

    /// Events emitted since the last call.
    pub fn take_events(&mut self) -> Vec<String> {
        self.take_emitted().into_iter().map(|e| e.0).collect()
    }

    /// Events emitted since the last call, with their values (`emit
    /// name(value)`; [`Value::None`] for a bare `emit name`).
    pub fn take_emitted(&mut self) -> Vec<(String, Value)> {
        self.dispatched = 0;
        std::mem::take(&mut self.events)
    }

    /// In an [`on`](Self::on) callback: the value the event was emitted
    /// with (`emit name(value)`); None outside a callback.
    pub fn event_value(&self) -> Option<&Value> {
        self.event_value.as_ref()
    }

    /// `v` as JSON, as `dump` and the MCP tools show values.
    pub fn value_json(&self, v: &Value) -> String {
        dump::value_json(v, &self.store)
    }

    /// The topmost visible element with handlers under (x, y).
    /// The topmost target at (x, y): overlays first, then the last in tree order.
    fn hit(&self, x: f64, y: f64) -> Option<usize> {
        let at = |i: &usize| {
            let t = &self.targets[*i];
            t.screen == self.current && self.target_at(t, x, y)
        };
        let all = (0..self.targets.len()).rev();
        all.clone()
            .filter(|&i| self.targets[i].overlay)
            .find(at)
            .or_else(|| all.filter(|&i| !self.targets[i].overlay).find(at))
    }

    /// (x, y) is in the target's box, inside its scrolls, and it is shown.
    fn target_at(&self, t: &Target, x: f64, y: f64) -> bool {
        let p = Point::new(x, y);
        frame_of(self.store.get(t.frame)).contains(p)
            && t.clips.iter().all(|c| frame_of(self.store.get(*c)).contains(p))
            && visible(&t.vis, &self.store)
    }

    /// A press at (x, y): runs `on outside` of the zones it is not in.
    fn outside(&mut self, x: f64, y: f64) {
        let p = Point::new(x, y);
        let hit: Vec<usize> = (0..self.zones.len())
            .filter(|&z| {
                let zone = &self.zones[z];
                let t = &self.targets[zone.target];
                t.screen == self.current
                    && visible(&t.vis, &self.store)
                    && !zone
                        .boxes
                        .iter()
                        .any(|(f, c)| visible(c, &self.store) && frame_of(self.store.get(*f)).contains(p))
            })
            .map(|z| self.zones[z].target)
            .collect();
        for t in hit {
            self.run(t, "outside", (x, y));
        }
    }

    /// Sets the time of the input that follows (ms, the clock of `frame`), so
    /// that a host drawing on demand gives handlers and drag speeds the
    /// event's time instead of the last frame's. Never moves time back.
    pub fn at(&mut self, now_ms: f64) {
        if now_ms > self.now {
            self.now = now_ms;
        }
    }

    /// Pointer at (x, y) in screen coordinates, button `down` or not.
    /// Runs handlers; call `frame` afterwards to see the result.
    pub fn pointer(&mut self, x: f64, y: f64, down: bool) {
        let over = self.hit(x, y);
        let moved = self.last_pointer != (x, y);
        self.last_pointer = (x, y);
        if over != self.hover {
            if let Some(h) = self.hover {
                self.store.set(self.targets[h].env.hovered, Value::Bool(false));
                self.run(h, "leave", (x, y));
            }
            if let Some(o) = over {
                self.store.set(self.targets[o].env.hovered, Value::Bool(true));
                self.run(o, "hover", (x, y));
            }
            self.hover = over;
        }
        let was_down = std::mem::replace(&mut self.down, down);
        if self.scroll_drag(x, y, down, was_down) {
            self.dispatch();
            return;
        }
        match (self.press, down) {
            (None, true) if !was_down => {
                self.outside(x, y);
                let f = over.filter(|&o| self.can_focus(o));
                if !over.is_some_and(|o| self.keeps_focus(o)) {
                    self.set_focus(f);
                }
                if let Some(o) = over {
                    self.place_caret(o, x, false);
                    self.press = Some(o);
                    (self.press_at, self.held) = (self.now, false);
                    self.store.set(self.targets[o].env.pressed, Value::Bool(true));
                    self.run(o, "press", (x, y));
                }
            }
            // the pressed element follows the pointer, also outside its box
            (Some(p), true) if moved => {
                self.place_caret(p, x, true);
                self.run(p, "drag", (x, y));
            }
            (Some(p), false) => {
                self.press = None;
                self.key_press = false;
                self.store.set(self.targets[p].env.pressed, Value::Bool(false));
                self.run(p, "release", (x, y));
                if over == Some(p) {
                    self.run(p, "click", (x, y));
                }
            }
            _ => {}
        }
        self.dispatch();
    }

    /// Scrolling by dragging: a press in a scroll (not on an element with
    /// `on drag`) that moves 6 px scrolls instead of clicking; on release the
    /// scroll keeps the drag's speed and slows down. True: the pointer event
    /// was a scroll drag.
    fn scroll_drag(&mut self, x: f64, y: f64, down: bool, was_down: bool) -> bool {
        if down && !was_down {
            let dragging = self.hit(x, y).is_some_and(|t| self.targets[t].handlers.iter().any(|h| h.0 == "drag"));
            self.drag = self.scroll_at(x, y).filter(|_| !dragging).map(|si| {
                let s = &mut self.scrolls[si];
                s.vel = 0.0;
                let pos = if s.vertical { y } else { x };
                Drag {
                    scroll: si,
                    origin: pos,
                    start: self.store.get(s.off).num(),
                    active: false,
                    sample: (self.now, pos),
                    vel: 0.0,
                }
            });
            return false;
        }
        let Some(d) = self.drag.as_mut() else { return false };
        let vertical = self.scrolls[d.scroll].vertical;
        let pos = if vertical { y } else { x };
        if !down {
            let (si, active, vel) = (d.scroll, d.active, d.vel);
            let sample = d.sample.0;
            self.drag = None;
            // a pointer held still before the release does not fling
            let still = self.now - sample > HOLD_MS;
            if active && !still {
                self.scrolls[si].vel = vel.clamp(-5.0, 5.0);
            }
            return active;
        }
        if !d.active && (pos - d.origin).abs() > DRAG_SLOP {
            d.active = true;
            // the press becomes a scroll: no click
            if let Some(p) = self.press.take() {
                self.store.set(self.targets[p].env.pressed, Value::Bool(false));
            }
        }
        let Some(d) = self.drag.as_mut() else { return false };
        if !d.active {
            return false;
        }
        if self.now > d.sample.0 {
            d.vel = (d.sample.1 - pos) / (self.now - d.sample.0);
            d.sample = (self.now, pos);
        }
        let (si, to) = (d.scroll, d.start - (pos - d.origin));
        self.set_scroll(si, to);
        true
    }

    /// A key: `Tab` and `Shift+Tab` move the focus through the focusable
    /// elements of the shown screen in tree order; any other key goes to the
    /// focused element as `on key` (`event.key`), and `Enter` or `Space` also
    /// click it. Names: `Enter`, `Space`, `Escape`, `Backspace`, `Delete`,
    /// `ArrowLeft` ... `ArrowDown`, `Home`, `End`, a character, with `Shift+`
    /// or `Ctrl+` in front when held.
    pub fn key(&mut self, key: &str) {
        self.send_key(key);
        self.dispatch();
    }

    /// A key pressed down (a keyboard that reports letting go, see
    /// [`Ui::key_up`]): Enter or Space on a focused element with `on hold`
    /// presses it as a finger would, so `pressed` is true and `on hold`
    /// runs after its `hold` time; any other key is [`Ui::key`].
    pub fn key_down(&mut self, key: &str) {
        if matches!(key, "Enter" | "Space") {
            if self.key_press {
                return;
            }
            let held =
                self.focus.filter(|&f| self.can_focus(f) && self.targets[f].handlers.iter().any(|h| h.0 == "hold"));
            if let (Some(f), None) = (held, self.press) {
                self.prop_pass();
                self.press = Some(f);
                self.key_press = true;
                (self.press_at, self.held) = (self.now, false);
                self.store.set(self.targets[f].env.pressed, Value::Bool(true));
                let c = frame_of(self.store.get(self.targets[f].frame)).center();
                self.run(f, "press", (c.x, c.y));
                self.dispatch();
                return;
            }
        }
        self.key(key);
    }

    /// The key held down repeats: [`Ui::key`], except while it presses an
    /// element ([`Ui::key_down`]).
    pub fn key_repeat(&mut self, key: &str) {
        if !(self.key_press && is_press_key(key)) {
            self.key(key);
        }
    }

    /// A key let go: ends a press of [`Ui::key_down`]. A hold that was not
    /// long enough does nothing.
    pub fn key_up(&mut self, key: &str) {
        if !(self.key_press && is_press_key(key)) {
            return;
        }
        self.key_press = false;
        if let Some(p) = self.press.take() {
            self.store.set(self.targets[p].env.pressed, Value::Bool(false));
            let c = frame_of(self.store.get(self.targets[p].frame)).center();
            self.run(p, "release", (c.x, c.y));
        }
        self.dispatch();
    }

    /// [`Ui::key`] without dispatching the events (also for `key` statements).
    fn send_key(&mut self, key: &str) {
        if key == "Tab" || key == "Shift+Tab" {
            let order: Vec<usize> = (0..self.targets.len()).filter(|&i| self.can_focus(i)).collect();
            if order.is_empty() {
                return;
            }
            let pos = self.focus.and_then(|f| order.iter().position(|&i| i == f));
            let next = match (pos, key == "Tab") {
                (None, true) => 0,
                (None, false) => order.len() - 1,
                (Some(p), true) => (p + 1) % order.len(),
                (Some(p), false) => (p + order.len() - 1) % order.len(),
            };
            self.set_focus(Some(order[next]));
        } else if let Some(f) = self.focus.filter(|&f| self.can_focus(f)) {
            self.prop_pass();
            let field = self.targets[f].field;
            if let Some(fi) = field {
                self.edit(f, fi, key);
            }
            let ev = Value::Record(Rc::new(vec![("key".into(), Value::Str(key.into()))]));
            self.run_with(f, "key", ev);
            if field.is_none() && (key == "Enter" || key == "Space") {
                let c = frame_of(self.store.get(self.targets[f].frame)).center();
                self.run(f, "click", (c.x, c.y));
            }
        }
    }

    /// Runs `on hold` of the pressed element once it was held for its `hold`
    /// time (default 600 ms) and the pointer is still on it.
    fn hold_check(&mut self) {
        let Some(p) = self.press else { return };
        if self.held || !self.targets[p].handlers.iter().any(|h| h.0 == "hold") {
            return;
        }
        let ms = self.targets[p].hold.as_ref().map_or(600.0, |(e, sc)| eval(e, sc, &self.store).num());
        if self.now - self.press_at >= ms
            && if self.key_press {
                // the focus moved on, or the element was disabled: no hold
                self.focus == Some(p) && self.can_focus(p)
            } else {
                self.hit(self.last_pointer.0, self.last_pointer.1) == Some(p)
            }
        {
            self.held = true;
            self.run(p, "hold", self.last_pointer);
            self.dispatch();
        }
    }

    /// A press on target `i` leaves the focus alone (`keep_focus: true`).
    fn keeps_focus(&self, i: usize) -> bool {
        self.targets[i].keep_focus.as_ref().is_some_and(|(e, sc)| eval(e, sc, &self.store).truthy())
    }

    /// A key in field `fi` (target `t`): edits its text, runs `on change`
    /// with the new text as `event.value`, or `on submit` on Enter.
    fn edit(&mut self, t: usize, fi: usize, key: &str) {
        let fb = self.fields[fi].clone();
        let text = eval(&fb.text.0, &fb.text.1, &self.store).text();
        let at = |s: Signal<Value>| self.store.get(s).num().max(0.0) as usize;
        let ts = text_style(&fb.props, &None, &self.store);
        let secret = is_secret(&fb.props, &self.store);
        // a secret is never copied out of its field
        if secret && matches!(key.strip_prefix("Shift+").unwrap_or(key), "Ctrl+c" | "Ctrl+x") {
            return;
        }
        let shown = if secret { mask(&text) } else { text.clone() };
        let stops = self.fonts.borrow_mut().carets(&shown, ts.size, ts.weight).into_iter().map(|p| p.0).collect();
        let mut e = field::Edit::new(text, at(fb.caret), at(fb.anchor)).with_stops(stops);
        let out = e.key(key, &mut self.clipboard);
        self.store.set(fb.caret, Value::Num(e.caret as f64));
        self.store.set(fb.anchor, Value::Num(e.anchor as f64));
        let value = Value::Record(Rc::new(vec![("value".into(), Value::Str(e.text))]));
        match out {
            field::Outcome::Changed => self.run_with(t, "change", value),
            field::Outcome::Submit => self.run_with(t, "submit", value),
            _ => {}
        }
    }

    /// A press (`extend`: a drag) at window x in field target `t` moves the caret there.
    fn place_caret(&mut self, t: usize, x: f64, extend: bool) {
        let Some(fi) = self.targets[t].field else { return };
        let fb = self.fields[fi].clone();
        let g = field_geom(&self.fonts, &fb, &self.store);
        let local = x - frame_of(self.store.get(fb.frame)).x0 + g.off;
        let stops = self.fonts.borrow_mut().carets(&g.text, g.size, g.weight);
        let i = field::caret_at(&stops, local);
        self.store.set(fb.caret, Value::Num(i as f64));
        if !extend {
            self.store.set(fb.anchor, Value::Num(i as f64));
        }
    }

    /// Text of the last copy or cut in a field (for the system clipboard).
    pub fn clipboard(&self) -> &str {
        &self.clipboard
    }

    /// What `Ctrl+v` in a field pastes.
    pub fn set_clipboard(&mut self, text: &str) {
        self.clipboard = text.into();
    }

    /// The element with keyboard focus moves to `to` (None: nowhere).
    fn set_focus(&mut self, to: Option<usize>) {
        if to == self.focus {
            return;
        }
        if let Some(old) = self.focus.take() {
            self.store.set(self.targets[old].env.focused, Value::Bool(false));
            if let Some(fi) = self.targets[old].field {
                self.store.set(self.fields[fi].focus, Value::Bool(false));
            }
            self.run(old, "blur", (f64::NAN, f64::NAN));
        }
        if let Some(new) = to {
            self.store.set(self.targets[new].env.focused, Value::Bool(true));
            if let Some(fi) = self.targets[new].field {
                self.store.set(self.fields[fi].focus, Value::Bool(true));
            }
            self.focus = Some(new);
            self.run(new, "focus", (f64::NAN, f64::NAN));
        }
    }

    fn can_focus(&self, i: usize) -> bool {
        let t = &self.targets[i];
        t.screen == self.current
            && visible(&t.vis, &self.store)
            && match &t.focusable {
                Some((e, sc)) => eval(e, sc, &self.store).truthy(),
                None => t.field.is_some(),
            }
    }

    /// Runs `target`'s handlers of `event`; `event.x`, `event.y` are the
    /// pointer in the element's own coordinates.
    fn run(&mut self, target: usize, event: &str, at: (f64, f64)) {
        let hs: Vec<Handler> = self.targets[target].handlers.iter().filter(|h| h.0 == event).cloned().collect();
        if hs.is_empty() {
            return;
        }
        // handlers read `prop`s as of the last event, not the last frame
        self.prop_pass();
        let f = frame_of(self.store.get(self.targets[target].frame));
        let ev =
            Value::Record(Rc::new(vec![("x".into(), Value::Num(at.0 - f.x0)), ("y".into(), Value::Num(at.1 - f.y0))]));
        self.run_with(target, event, ev);
    }

    /// Runs `target`'s handlers of `event` with the value of `event`.
    fn run_with(&mut self, target: usize, event: &str, ev: Value) {
        let hs: Vec<Handler> = self.targets[target].handlers.iter().filter(|h| h.0 == event).cloned().collect();
        if hs.is_empty() {
            return;
        }
        self.prop_pass();
        for (_, body, sc) in hs {
            self.stmts(&body, &with_event(&sc, ev.clone()));
        }
    }

    fn stmts(&mut self, body: &[Stmt], sc: &Rc<Scope>) {
        for s in body {
            match s {
                Stmt::Emit(n, value) => {
                    let v: Value = value.as_ref().map(|e| eval(e, sc, &self.store)).unwrap_or_default();
                    match sc.env.relay.get(&n.text).cloned() {
                        // a component's event: run the handlers where it is used
                        Some(hs) => {
                            let ev = Value::Record(Rc::new(vec![("value".into(), v)]));
                            for (body, caller) in hs {
                                self.stmts(&body, &with_event(&caller, ev.clone()));
                            }
                        }
                        // nobody handles this component's event
                        None if !self.screens.iter().any(|s| Rc::ptr_eq(&s.env, &sc.env)) => {}
                        None => self.events.push((n.text.clone(), v)),
                    }
                }
                Stmt::Key(e) => {
                    if !self.typing && self.typed.len() < 64 {
                        self.typed.push(eval(e, sc, &self.store).text());
                    }
                }
                Stmt::Assign(n, e) => {
                    let v = eval(e, sc, &self.store);
                    if let Some(sig) = sc.env.decls.get(&n.text) {
                        self.store.set(*sig, v);
                    }
                }
            }
        }
    }

    fn dispatch(&mut self) {
        // keys of `key` statements, in order; those sent from `on key` while
        // these are delivered are dropped (no loops)
        if !self.typing && !self.typed.is_empty() {
            self.typing = true;
            for k in std::mem::take(&mut self.typed) {
                self.send_key(&k);
            }
            self.typed.clear();
            self.typing = false;
        }
        // only events not dispatched before (they stay for take_events)
        let evs = self.events[self.dispatched.min(self.events.len())..].to_vec();
        self.dispatched = self.events.len();
        if self.callbacks.is_empty() {
            return;
        }
        for (e, v) in evs {
            if let Some(mut cbs) = self.callbacks.remove(&e) {
                for cb in cbs.iter_mut() {
                    self.event_value = Some(v.clone());
                    cb(self);
                    self.event_value = None;
                }
                let added = self.callbacks.remove(&e).unwrap_or_default();
                cbs.extend(added);
                self.callbacks.insert(e, cbs);
            }
        }
    }

    /// Number of layout nodes (elements) and scene nodes.
    pub fn counts(&self) -> (usize, usize) {
        (self.layout.len(), self.lbinds.iter().filter(|l| matches!(l.el, El::Rect | El::Text | El::Path)).count())
    }
}

/// A tween of 0 ms without delay (a theme without motion): no motion.
fn instant(timing: &Timing, sc: &Scope, st: &Store) -> bool {
    match timing {
        Timing::Tween { duration, delay, .. } => {
            eval(duration, sc, st).num() <= 0.0 && delay.as_ref().is_none_or(|x| eval(x, sc, st).num() <= 0.0)
        }
        Timing::Spring { .. } => false,
    }
}

fn start_anim(an: &mut Animator, st: &Store, aux: Signal<f64>, target: f64, timing: &Timing, sc: &Scope, now: f64) {
    match timing {
        Timing::Tween { duration, easing, delay } => {
            let d = eval(duration, sc, st).num();
            let delay = delay.as_ref().map_or(0.0, |x| eval(x, sc, st).num());
            let e = match easing {
                Some(Easing::Named(n)) => match n.text.as_str() {
                    "ease-in" => AnimEasing::EaseIn,
                    "ease-out" => AnimEasing::EaseOut,
                    "ease-in-out" => AnimEasing::EaseInOut,
                    _ => AnimEasing::Linear,
                },
                Some(Easing::Cubic(a, _)) => {
                    let n: Vec<f64> = a.iter().map(|x| eval(x, sc, st).num()).collect();
                    AnimEasing::CubicBezier(
                        n.first().copied().unwrap_or(0.0),
                        n.get(1).copied().unwrap_or(0.0),
                        n.get(2).copied().unwrap_or(1.0),
                        n.get(3).copied().unwrap_or(1.0),
                    )
                }
                None => AnimEasing::EaseOut,
            };
            an.tween_after(st, aux, target, delay, d, e, now);
        }
        Timing::Spring { args, .. } => {
            let v: Vec<Value> = args.iter().map(|x| eval(x, sc, st)).collect();
            let s = match v.first().and_then(Value::word) {
                Some("bouncy") => Spring::BOUNCY,
                Some("smooth") => Spring::SMOOTH,
                Some(_) => Spring::SNAPPY,
                None if v.len() >= 2 => {
                    Spring { stiffness: v[0].num(), damping: v[1].num(), mass: v.get(2).map_or(1.0, Value::num) }
                }
                None => Spring::SNAPPY,
            };
            an.spring_to(st, aux, target, s, now);
        }
    }
}

fn empty_env(st: &mut Store, tokens: Tokens, clock: Signal<Value>, root: Signal<Value>) -> Env {
    Env {
        decls: HashMap::new(),
        params: HashMap::new(),
        defaults: HashMap::new(),
        pressed: st.signal(Value::Bool(false)),
        hovered: st.signal(Value::Bool(false)),
        focused: st.signal(Value::Bool(false)),
        clock,
        root,
        tokens,
        events: vec![],
        relay: HashMap::new(),
        dir: Rc::new(std::path::PathBuf::new()),
    }
}

/// Slots a repeat over a changing list gets at least (06 lints longer lists).
const REPEAT_SLOTS: usize = 32;
/// Elements one Ui builds at most (all screens, after run-time repeats).
const MAX_BUILT: usize = 50_000;
/// Screen size limits (a screen is one RGBA pixmap of this size).
const MAX_SIDE: f64 = 8192.0;
const MAX_PIXELS: f64 = 16_777_216.0;
/// Most items any repeat shows.
const MAX_REPEAT: usize = 1000;

/// `i < count(over)`: repeat slot `i` is shown.
fn slot_cond(over: &Expr, i: usize, span: glidepane_lang::Span) -> Expr {
    use glidepane_lang::ast::{ExprKind as K, Name};
    let e = |kind| Expr { kind, span };
    let count = e(K::Call(Name { text: "#count".into(), span }, vec![over.clone()]));
    e(K::Binary("<", Box::new(e(K::Number(i as f64, glidepane_lang::lexer::Unit::None))), Box::new(count)))
}

/// `sc` with the local `event` set.
fn with_event(sc: &Rc<Scope>, ev: Value) -> Rc<Scope> {
    let mut locals = sc.locals.clone();
    locals.push(("event".into(), ev));
    Rc::new(Scope { env: sc.env.clone(), locals, frame: sc.frame, parent_frame: sc.parent_frame })
}

fn empty_scope(st: &mut Store, tokens: Tokens) -> Scope {
    let clock = st.signal(Value::Num(0.0));
    let env = Rc::new(empty_env(st, tokens, clock, clock));
    let f = env.pressed;
    Scope { env, locals: vec![], frame: f, parent_frame: f }
}

fn type_default(ty: &Type) -> Value {
    match ty {
        Type::Float | Type::Int | Type::Angle | Type::Duration => Value::Num(0.0),
        Type::Bool => Value::Bool(false),
        Type::String => Value::Str(String::new()),
        Type::Color | Type::Brush => Value::Color(Color::rgba(0, 0, 0, 0)),
        Type::Path => Value::Path(Rc::default()),
        Type::List(_) => Value::List(Rc::default()),
    }
}

fn default_expr(ty: &Type) -> glidepane_lang::ast::ExprKind {
    use glidepane_lang::ast::ExprKind as K;
    use glidepane_lang::lexer::Unit;
    match ty {
        Type::Bool => K::Bool(false),
        Type::String => K::Str(vec![]),
        Type::Color | Type::Brush => K::Color(0),
        Type::List(_) => K::List(vec![]),
        _ => K::Number(0.0, Unit::None),
    }
}

fn element_kind(name: &str) -> El {
    match name {
        "rect" => El::Rect,
        "text" => El::Text,
        "field" => El::Field,
        "scroll" => El::Scroll,
        "path" => El::Path,
        "image" => El::Image,
        "row" => El::Row,
        "column" => El::Column,
        "grid" => El::Grid,
        _ => El::Group,
    }
}

fn own_props(block: &Block, sc: &Rc<Scope>) -> Vec<(Property, Rc<Scope>)> {
    block
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Property(p) => Some((p.clone(), sc.clone())),
            _ => None,
        })
        .collect()
}

fn own_handlers(block: &Block, sc: &Rc<Scope>) -> Vec<Handler> {
    block
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Handler { event, body } => Some((event.text.clone(), body.clone(), sc.clone())),
            _ => None,
        })
        .collect()
}

fn frame_of(v: &Value) -> Rect {
    match v {
        Value::Frame([x, y, w, h]) => Rect::new(*x, *y, x + w, y + h),
        _ => Rect::ZERO,
    }
}

/// A brush over the box `f`.
fn paint_of(v: &Value, f: Rect) -> Option<Paint> {
    match v {
        Value::Linear(angle, colors) if colors.len() >= 2 => {
            let a = angle.to_radians();
            let dir = (a.sin(), -a.cos());
            let half = ((f.width() * a.sin()).abs() + (f.height() * a.cos()).abs()) / 2.0;
            let c = f.center();
            let n = (colors.len() - 1) as f32;
            Some(Paint::Linear {
                start: Point::new(c.x - dir.0 * half, c.y - dir.1 * half),
                end: Point::new(c.x + dir.0 * half, c.y + dir.1 * half),
                stops: colors.iter().enumerate().map(|(i, c)| (i as f32 / n, *c)).collect(),
            })
        }
        _ => v.color().filter(|c| c.a > 0).map(Paint::Solid),
    }
}

fn dim(v: &Value) -> Dim {
    match v {
        Value::Word(w) if w == "fill" => Dim::Fill,
        Value::None => Dim::Auto,
        v => Dim::Px(v.num() as f32),
    }
}

fn al(v: Option<&Value>, default: Al) -> Al {
    match v.and_then(Value::word) {
        Some("start") => Al::Start,
        Some("center") => Al::Center,
        Some("end") => Al::End,
        Some("fill") => Al::Fill,
        _ => default,
    }
}

fn text_style(props: &Props, arg: &Option<(Expr, Rc<Scope>)>, r: &dyn Read) -> TextStyle {
    let text = arg.as_ref().map(|(e, sc)| eval(e, sc, r).text()).unwrap_or_default();
    let font = props.values("font", r).unwrap_or_default();
    TextStyle {
        text,
        size: font.first().map_or(14.0, |v| v.num() as f32),
        weight: font.get(1).filter(|v| matches!(v, Value::Num(_))).map_or(400.0, |v| v.num() as f32),
        wrap: props.one("wrap", r).is_some_and(|v| v.truthy()),
        lines: props.one("lines", r).map(|v| v.num().max(1.0) as u32),
    }
}

fn style_of(l: &LBind, t: &Tracker) -> (Style, Option<TextStyle>) {
    let r: &dyn Read = t;
    let p = &l.props;
    let mut s = Style::default();
    if let Some(v) = p.values("at", r) {
        s.at = (v.first().map_or(0.0, |x| x.num() as f32), v.get(1).map_or(0.0, |x| x.num() as f32));
    }
    if let Some(v) = p.values("size", r) {
        s.w = v.first().map_or(Dim::Auto, dim);
        s.h = v.get(1).map_or(Dim::Auto, dim);
    }
    if let Some(v) = p.one("w", r) {
        s.w = dim(&v);
    }
    if let Some(v) = p.one("h", r) {
        s.h = dim(&v);
    }
    if let Some(v) = p.one("grow", r) {
        s.grow = v.num() as f32;
    }
    if matches!(l.el, El::Row | El::Column | El::Grid) {
        if let Some(v) = p.one("gap", r) {
            s.gap = v.num() as f32;
        }
        if let Some(v) = p.values("padding", r) {
            let n: Vec<f32> = v.iter().map(|x| x.num() as f32).collect();
            s.padding = match n.len() {
                0 => [0.0; 4],
                1 => [n[0]; 4],
                2 | 3 => [n[0], n[1], n[0], n[1]],
                _ => [n[0], n[1], n[2], n[3]],
            };
        }
        if let Some(v) = p.values("align", r) {
            s.align = (al(v.first(), Al::Start), al(v.get(1), Al::Fill));
        }
    }
    if let Some(v) = p.values("cell", r) {
        let n = |i: usize, d: f64| v.get(i).map_or(d, Value::num).max(0.0) as u16;
        s.cell = Some((n(0, 0.0), n(1, 0.0), n(2, 1.0), n(3, 1.0)));
    }
    let text = match l.el {
        El::Text => Some(text_style(p, &l.arg, r)),
        // one line, as tall as the font; as wide as its text unless sized
        El::Field => Some(TextStyle { text: "Hg".into(), wrap: false, lines: Some(1), ..text_style(p, &None, r) }),
        _ => None,
    };
    (s, text)
}

/// The numbers inside a value, in order (colour channels 0..255).
fn flatten(v: &Value) -> Vec<f64> {
    let mut out = vec![];
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Num(n) => out.push(*n),
            Value::Color(c) => out.extend([c.r, c.g, c.b, c.a].map(f64::from)),
            Value::Point(x, y) => out.extend([*x, *y]),
            Value::Frame(f) => out.extend(f),
            Value::Linear(a, cs) => {
                out.push(*a);
                for c in cs {
                    walk(&Value::Color(*c), out);
                }
            }
            Value::List(l) => l.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    walk(v, &mut out);
    out
}

/// Whether `b` can be reached from `a` by moving numbers only.
fn same_shape(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Num(_), Value::Num(_))
        | (Value::Color(_), Value::Color(_))
        | (Value::Point(..), Value::Point(..))
        | (Value::Frame(_), Value::Frame(_)) => true,
        (Value::Linear(_, x), Value::Linear(_, y)) => x.len() == y.len(),
        (Value::List(x), Value::List(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| same_shape(a, b)),
        _ => a == b,
    }
}

/// `template` with its numbers taken from `nums`.
fn unflatten(template: &Value, nums: &mut impl Iterator<Item = f64>) -> Value {
    let mut n = |d: f64| nums.next().unwrap_or(d);
    match template {
        Value::Num(v) => Value::Num(n(*v)),
        Value::Color(c) => {
            let mut ch = |x: u8| n(x as f64).round().clamp(0.0, 255.0) as u8;
            Value::Color(Color::rgba(ch(c.r), ch(c.g), ch(c.b), ch(c.a)))
        }
        Value::Point(x, y) => Value::Point(n(*x), n(*y)),
        Value::Frame(f) => Value::Frame(f.map(&mut n)),
        Value::Linear(a, cs) => {
            let a = n(*a);
            let cs = cs.iter().map(|c| match unflatten(&Value::Color(*c), nums) {
                Value::Color(c) => c,
                _ => *c,
            });
            Value::Linear(a, cs.collect())
        }
        Value::List(l) => Value::List(Rc::new(l.iter().map(|x| unflatten(x, nums)).collect())),
        other => other.clone(),
    }
}

/// The kit built into the binary: `use "@kit"` reads all of it,
/// `use "@kit/input.gp"` one part.
pub const KIT: &[(&str, &str)] = &[
    ("@kit/all.gp", "use \"theme.gp\"\nuse \"input.gp\"\nuse \"display.gp\"\nuse \"overlay.gp\"\n"),
    ("@kit/theme.gp", include_str!("../../kit/theme.gp")),
    ("@kit/input.gp", include_str!("../../kit/input.gp")),
    ("@kit/display.gp", include_str!("../../kit/display.gp")),
    ("@kit/overlay.gp", include_str!("../../kit/overlay.gp")),
];

/// The picture of an `image` element now (None: none to show).
fn image_of(
    images: &std::cell::RefCell<images::Images>,
    arg: &Option<(Expr, Rc<Scope>)>,
    r: &dyn Read,
) -> Option<crate::core::scene::ImageData> {
    image_result(images, arg, r).ok()
}

/// The picture of an `image` element, or why there is none.
pub(crate) fn image_result(
    images: &std::cell::RefCell<images::Images>,
    arg: &Option<(Expr, Rc<Scope>)>,
    r: &dyn Read,
) -> Result<crate::core::scene::ImageData, String> {
    let (e, sc) = arg.as_ref().ok_or("no file named")?;
    let src = eval(e, sc, r).text();
    images.borrow_mut().get(&src, &sc.env.dir, r)
}

/// The folder of a source file (named by its path).
fn dir_of(name: &str) -> std::path::PathBuf {
    Path::new(name).parent().map(Path::to_path_buf).unwrap_or_default()
}

/// A loader for `path` reading inside `allowed` (None: its folder), with the
/// built-in kit.
pub(crate) fn loader_for(path: &Path, allowed: Option<&[std::path::PathBuf]>) -> Result<Loader, Error> {
    Ok(match allowed {
        Some(a) => Loader::new(a),
        None => Loader::for_file(path),
    }?
    .with_builtin(KIT))
}
