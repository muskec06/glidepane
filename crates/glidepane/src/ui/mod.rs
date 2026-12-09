//! Runs a `.gp` screen (docs/ui-language-v0.md): builds the scene and the
//! layout from the checked AST and keeps them up to date through bindings on
//! the reactive store.
//!
//! - Every element gets a layout node and a frame signal (its box in screen
//!   coordinates); rect, text and path also get a flat scene node whose
//!   binding reads the frame and the element's properties.
//! - `in` and `out` are signals the app reads and writes with `set` / `get`;
//!   `prop` is a binding, animated with `animate` (numbers only, for now).
//! - `repeat` is expanded when the screen is built; `if` binds visibility.
//! - Pointer input (`pointer`) runs `on click/press/release/hover/leave`
//!   handlers of the topmost element under the pointer.

mod value;

pub use value::{Value, fmt_num};

use crate::core::Color;
use crate::core::anim::{Animator, Easing as AnimEasing, Spring};
use crate::core::kurbo::{Affine, Point, Rect, RoundedRect};
use crate::core::reactive::{Signal, Store, Tracker, stale};
use crate::core::scene::{Align, IRect, NodeKind as SKind, Paint, Scene, StrokeStyle};
use crate::demo::SharedFonts;
use crate::layout::{Al, Dim, Kind as LKind, Layout, Style, TextStyle};
use glidepane_lang::ast::{Block, Child, Component, DeclKind, Easing, Expr, File, Item, Property, Stmt, Timing, Type};
use glidepane_lang::{Error, Loader};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use value::{Env, Read, Scope, eval};

type Deps = Vec<(usize, u64)>;
type Callback = Box<dyn FnMut(&mut Ui)>;

/// A `prop` binding of a component or the screen.
struct PropBind {
    signal: Signal<Value>,
    expr: Expr,
    scope: Rc<Scope>,
    deps: Deps,
    /// Animated numbers go through this signal.
    anim: Option<(Signal<f64>, Timing, Rc<Scope>)>,
    first: bool,
}

/// Properties of one element with the scope each was written in.
#[derive(Clone)]
struct Props(Vec<(Property, Rc<Scope>)>);

impl Props {
    fn get(&self, name: &str) -> Option<&(Property, Rc<Scope>)> {
        self.0.iter().rev().find(|(p, _)| p.name.text == name)
    }
    fn values(&self, name: &str, r: &dyn Read) -> Option<Vec<Value>> {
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
    Path,
    Image,
    Row,
    Column,
    Grid,
}

/// A layout node's binding: style (and text) from properties.
struct LBind {
    node: usize,
    el: El,
    props: Props,
    arg: Option<(Expr, Rc<Scope>)>,
    frame: Signal<Value>,
    deps: Deps,
}

/// Conditions that must all hold for an element to show (`if`, `visible`).
type Vis = Rc<Vec<(Expr, Rc<Scope>)>>;

fn visible(vis: &Vis, r: &dyn Read) -> bool {
    vis.iter().all(|(e, sc)| eval(e, sc, r).truthy())
}

type Handler = (String, Vec<Stmt>, Rc<Scope>);

/// An element with pointer handlers.
struct Target {
    frame: Signal<Value>,
    vis: Vis,
    env: Rc<Env>,
    handlers: Vec<Handler>,
}

pub struct Ui {
    store: Store,
    scene: Scene,
    layout: Layout,
    fonts: SharedFonts,
    animator: Animator,
    screen: Rc<Env>,
    root: usize,
    props: Vec<PropBind>,
    lbinds: Vec<LBind>,
    targets: Vec<Target>,
    hover: Option<usize>,
    press: Option<usize>,
    /// Button state of the last `pointer` call.
    down: bool,
    events: Vec<String>,
    callbacks: HashMap<String, Vec<Callback>>,
    laid_out: bool,
    now: f64,
}

/// What a screen is built from.
struct Builder<'a> {
    components: HashMap<&'a str, &'a Component>,
    tokens: Rc<HashMap<String, Value>>,
}

impl Ui {
    /// Loads `path` (its folder is the allowed folder) and builds `screen`
    /// (None: the first screen of the file).
    pub fn load(path: &Path, screen: Option<&str>, fonts: SharedFonts) -> Result<Ui, Vec<Error>> {
        let loader = Loader::for_file(path).map_err(|e| vec![e])?;
        let program = loader.load(path)?;
        let name = match screen {
            Some(s) => s.to_string(),
            None => program.screens.first().map(|s| s.0.clone()).unwrap_or_default(),
        };
        Ok(Ui::build(&program.files, &name, fonts))
    }

    fn build(files: &[File], screen: &str, fonts: SharedFonts) -> Ui {
        let mut st = Store::new();
        // Tokens of the first theme.
        let mut tokens = HashMap::new();
        if let Some(theme) = files.iter().flat_map(|f| f.themes.iter()).next() {
            let empty = empty_scope(&mut st, Rc::new(HashMap::new()));
            for t in &theme.tokens {
                if let Some(e) = t.values.first() {
                    tokens.insert(t.name.text.clone(), eval(e, &empty, &st));
                }
            }
        }
        let b = Builder {
            components: files.iter().flat_map(|f| f.components.iter()).map(|c| (c.name.text.as_str(), c)).collect(),
            tokens: Rc::new(tokens),
        };
        let sc = files.iter().flat_map(|f| f.screens.iter()).find(|s| s.name.text == screen);
        let mut ui = Ui {
            scene: Scene::new(1, 1, Color::rgb(0, 0, 0)),
            store: st,
            layout: Layout::new(),
            fonts,
            animator: Animator::new(),
            screen: Rc::new(empty_env(&mut Store::new(), b.tokens.clone())),
            root: 0,
            props: vec![],
            lbinds: vec![],
            targets: vec![],
            hover: None,
            press: None,
            down: false,
            events: vec![],
            callbacks: HashMap::new(),
            laid_out: false,
            now: 0.0,
        };
        let Some(sc) = sc else { return ui };
        let frame = ui.store.signal(Value::Frame([0.0; 4]));
        let env = Rc::new(ui.env(&sc.body, HashMap::new(), HashMap::new(), &b));
        ui.screen = env.clone();
        let scope = Rc::new(Scope { env, locals: vec![], frame, parent_frame: frame });
        ui.decl_props(&sc.body, &scope);
        let props = Props(own_props(&sc.body, &scope));
        let size = props.values("size", &ui.store).unwrap_or_default();
        let (w, h) = (size.first().map_or(800.0, Value::num), size.get(1).map_or(480.0, Value::num));
        let bg =
            props.one("fill", &ui.store).and_then(|v| v.color()).or_else(|| b.tokens.get("bg").and_then(Value::color));
        ui.scene = Scene::new(w as u32, h as u32, bg.unwrap_or(Color::rgb(0, 0, 0)));
        ui.root = ui.layout.add(None, LKind::Box, Style::px(w as f32, h as f32));
        ui.store.set(frame, Value::Frame([0.0, 0.0, w, h]));
        let vis: Vis = Rc::new(vec![]);
        ui.children(&sc.body, &scope, ui.root, frame, &vis, &b);
        ui.layout_pass();
        ui
    }

    /// The env of a screen or component body: its declarations.
    fn env(
        &mut self,
        body: &Block,
        params: HashMap<String, (Expr, Rc<Scope>)>,
        defaults: HashMap<String, Expr>,
        b: &Builder,
    ) -> Env {
        let mut env = empty_env(&mut self.store, b.tokens.clone());
        env.params = params;
        env.defaults = defaults;
        let tmp = Rc::new(Scope {
            env: Rc::new(empty_env(&mut self.store, b.tokens.clone())),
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
                        Some((self.store.signal(0.0f64), timing.clone(), scope.clone()))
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
                Child::Element { name, arg, block } => {
                    let sc = Rc::new(scope.child(self.store.signal(Value::Frame([0.0; 4])), pframe));
                    let el = element_kind(&name.text);
                    let props = Props(own_props(block, &sc));
                    let handlers = own_handlers(block, &sc);
                    let arg = arg.clone().map(|a| (a, sc.clone()));
                    self.element(el, props, arg, handlers, vec![(block, sc)], lparent, vis, b);
                }
                Child::Instance { name, block } => self.instance(&name.text, block, scope, lparent, pframe, vis, b),
                Child::Repeat { var, over, block, .. } => {
                    let items = match eval(over, scope, &self.store) {
                        Value::List(l) => l.as_ref().clone(),
                        v => (0..v.num().max(0.0) as usize).map(|i| Value::Num(i as f64)).collect(),
                    };
                    for it in items {
                        let mut locals = scope.locals.clone();
                        locals.push((var.text.clone(), it));
                        let sc = Rc::new(Scope {
                            env: scope.env.clone(),
                            locals,
                            frame: scope.frame,
                            parent_frame: scope.parent_frame,
                        });
                        self.children(block, &sc, lparent, pframe, vis, b);
                    }
                }
                Child::If { cond, block, .. } => {
                    let mut v = vis.as_ref().clone();
                    v.push((cond.clone(), scope.clone()));
                    self.children(block, scope, lparent, pframe, &Rc::new(v), b);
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
        // Typed defaults for parameters nobody gave.
        for p in &c.params {
            if !env.params.contains_key(&p.name.text) && !env.defaults.contains_key(&p.name.text) {
                let e = Expr { kind: default_expr(&p.ty), span: p.name.span };
                env.defaults.insert(p.name.text.clone(), e);
            }
        }
        let env = Rc::new(env);
        let sc = Rc::new(Scope { env: env.clone(), locals: vec![], frame, parent_frame: pframe });
        self.decl_props(&c.body, &sc);
        let mut props = own_props(&c.body, &sc);
        props.extend(caller_props);
        let mut handlers = own_handlers(&c.body, &sc);
        handlers.extend(own_handlers(block, &caller_sc));
        let el = element_kind(&c.base.text);
        self.element(el, Props(props), None, handlers, vec![(&c.body, sc), (block, caller_sc)], lparent, vis, b);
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
        self.lbinds.push(LBind { node, el, props: props.clone(), arg: arg.clone(), frame, deps: vec![] });
        let vis: Vis = match props.get("visible") {
            Some((p, sc)) if !p.values.is_empty() => {
                let mut v = vis.as_ref().clone();
                v.push((p.values[0].clone(), sc.clone()));
                Rc::new(v)
            }
            _ => vis.clone(),
        };
        self.paint(el, &props, arg, frame, &vis);
        if !handlers.is_empty() {
            self.targets.push(Target { frame, vis: vis.clone(), env: bodies[0].1.env.clone(), handlers });
        }
        for (block, sc) in bodies {
            self.children(block, &sc, node, frame, &vis, b);
        }
    }

    /// Adds the scene node of a rect, text or path.
    fn paint(&mut self, el: El, props: &Props, arg: Option<(Expr, Rc<Scope>)>, frame: Signal<Value>, vis: &Vis) {
        let placeholder = SKind::Rect { rect: RoundedRect::new(0.0, 0.0, 0.0, 0.0, 0.0), fill: None, border: None };
        let props = props.clone();
        let vis = vis.clone();
        match el {
            El::Rect => {
                let id = self.scene.add(Scene::ROOT, placeholder);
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
                let id = self.scene.add(Scene::ROOT, placeholder);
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
                let id = self.scene.add(Scene::ROOT, placeholder);
                let fonts = self.fonts.clone();
                self.scene.bind(id, move |t, n| {
                    let r: &dyn Read = t;
                    let f = frame_of(&r.read(frame));
                    let ts = text_style(&props, &arg, r);
                    let color = props
                        .one("color", r)
                        .and_then(|v| v.color())
                        .or_else(|| {
                            props.0.first().and_then(|(_, sc)| sc.env.tokens.get("text")).and_then(Value::color)
                        })
                        .unwrap_or(Color::rgb(255, 255, 255));
                    let al = props.values("align", r).unwrap_or_default();
                    let word = |i: usize| al.get(i).and_then(Value::word).unwrap_or("start").to_string();
                    let align = match word(0).as_str() {
                        "center" => Align::Center,
                        "end" => Align::End,
                        _ => Align::Start,
                    };
                    let th = fonts.borrow_mut().measure(&ts.text, None, ts.size, ts.weight, ts.lines).1 as f64;
                    let y = match word(1).as_str() {
                        "center" => f.y0 + (f.height() - th) / 2.0,
                        "bottom" | "end" => f.y1 - th,
                        _ => f.y0,
                    };
                    let text = fonts.borrow_mut().fit(&ts.text, f.width() as f32 + 0.5, ts.size, ts.weight, 1);
                    n.kind = SKind::Text {
                        text,
                        origin: Point::new(f.x0, y),
                        width: f.width(),
                        size: ts.size,
                        weight: ts.weight,
                        color,
                        align,
                    };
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
            match (&p.anim, &v) {
                (Some((aux, timing, sc)), Value::Num(target)) => {
                    let (aux, target) = (*aux, *target);
                    if first {
                        self.store.set(aux, target);
                        self.store.set(p.signal, v.clone());
                    } else {
                        let timing = timing.clone();
                        let sc = sc.clone();
                        start_anim(&mut self.animator, &self.store, aux, target, &timing, &sc, self.now);
                    }
                }
                _ => {
                    let s = p.signal;
                    if *self.store.get(s) != v {
                        self.store.set(s, v);
                        changed = true;
                    }
                }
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
            let (style, text) = style_of(l, &t);
            let deps = t.into_deps();
            let node = l.node;
            self.lbinds[i].deps = deps;
            self.layout.set_style(node, style);
            if let Some(ts) = text {
                self.layout.set_text_style(node, ts);
            }
            restyled = true;
        }
        self.laid_out = true;
        if !restyled {
            return false;
        }
        let (w, h) = (self.scene.width as f32, self.scene.height as f32);
        {
            let mut fonts = self.fonts.borrow_mut();
            let mut m = crate::measure_with(&mut fonts);
            self.layout.compute(self.root, w, h, &mut m);
        }
        let mut changed = false;
        for l in &self.lbinds {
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
        self.animator.tick(&mut self.store, now_ms);
        for p in &self.props {
            if let Some((aux, ..)) = &p.anim {
                let v = Value::Num(*self.store.get(*aux));
                self.store.set(p.signal, v);
            }
        }
        for _ in 0..4 {
            let a = self.prop_pass();
            let b = self.layout_pass();
            if !a && !b {
                break;
            }
        }
        self.scene.update(&self.store);
        self.scene.take_damage(4)
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Sets an `in` (or `out`) value of the screen. Unknown names are ignored
    /// and return false.
    pub fn set(&mut self, name: &str, v: impl Into<Value>) -> bool {
        match self.screen.decls.get(name) {
            Some(s) => {
                self.store.set(*s, v.into());
                true
            }
            None => false,
        }
    }

    /// Reads a declared value of the screen.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.screen.decls.get(name).map(|s| self.store.get(*s).clone())
    }

    /// Calls `f` when the screen emits `event`.
    pub fn on(&mut self, event: &str, f: impl FnMut(&mut Ui) + 'static) {
        self.callbacks.entry(event.to_string()).or_default().push(Box::new(f));
    }

    /// Events emitted since the last call.
    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    /// The topmost visible element with handlers under (x, y).
    fn hit(&self, x: f64, y: f64) -> Option<usize> {
        (0..self.targets.len()).rev().find(|&i| {
            let t = &self.targets[i];
            frame_of(self.store.get(t.frame)).contains(Point::new(x, y)) && visible(&t.vis, &self.store)
        })
    }

    /// Pointer at (x, y) in screen coordinates, button `down` or not.
    /// Runs handlers; call `frame` afterwards to see the result.
    pub fn pointer(&mut self, x: f64, y: f64, down: bool) {
        let over = self.hit(x, y);
        if over != self.hover {
            if let Some(h) = self.hover {
                self.store.set(self.targets[h].env.hovered, Value::Bool(false));
                self.run(h, "leave");
            }
            if let Some(o) = over {
                self.store.set(self.targets[o].env.hovered, Value::Bool(true));
                self.run(o, "hover");
            }
            self.hover = over;
        }
        let was_down = std::mem::replace(&mut self.down, down);
        match (self.press, down) {
            (None, true) if !was_down => {
                if let Some(o) = over {
                    self.press = Some(o);
                    self.store.set(self.targets[o].env.pressed, Value::Bool(true));
                    self.run(o, "press");
                }
            }
            (Some(p), false) => {
                self.press = None;
                self.store.set(self.targets[p].env.pressed, Value::Bool(false));
                self.run(p, "release");
                if over == Some(p) {
                    self.run(p, "click");
                }
            }
            _ => {}
        }
        self.dispatch();
    }

    fn run(&mut self, target: usize, event: &str) {
        let hs: Vec<Handler> = self.targets[target].handlers.iter().filter(|h| h.0 == event).cloned().collect();
        for (_, body, sc) in hs {
            self.stmts(&body, &sc);
        }
    }

    fn stmts(&mut self, body: &[Stmt], sc: &Rc<Scope>) {
        for s in body {
            match s {
                Stmt::Emit(n) => self.events.push(n.text.clone()),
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
        if self.callbacks.is_empty() {
            return;
        }
        let evs = self.events.clone();
        for e in evs {
            if let Some(mut cbs) = self.callbacks.remove(&e) {
                for cb in cbs.iter_mut() {
                    cb(self);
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

fn start_anim(an: &mut Animator, st: &Store, aux: Signal<f64>, target: f64, timing: &Timing, sc: &Scope, now: f64) {
    match timing {
        Timing::Tween { duration, easing } => {
            let d = eval(duration, sc, st).num();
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
            an.tween(st, aux, target, d, e, now);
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

fn empty_env(st: &mut Store, tokens: Rc<HashMap<String, Value>>) -> Env {
    Env {
        decls: HashMap::new(),
        params: HashMap::new(),
        defaults: HashMap::new(),
        pressed: st.signal(Value::Bool(false)),
        hovered: st.signal(Value::Bool(false)),
        tokens,
        events: vec![],
    }
}

fn empty_scope(st: &mut Store, tokens: Rc<HashMap<String, Value>>) -> Scope {
    let env = Rc::new(empty_env(st, tokens));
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
    let text = (l.el == El::Text).then(|| text_style(p, &l.arg, r));
    (s, text)
}
