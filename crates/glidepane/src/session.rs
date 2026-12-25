//! One headless session behind the `glidepane` command and its MCP server
//!: load a `.gp` screen, set values, send input, move time,
//! and get a screenshot, a scene dump or lints back. Files are read only
//! inside the folders the caller allowed; nothing goes to the network.

use crate::demo::{SharedFonts, shared_fonts};
use crate::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use crate::ui::{Transition, Ui, Value, lints_json};
use serde_json::{Value as Json, json};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Time a freshly loaded screen is run for, so enter motions settle (ms).
pub const SETTLE_MS: f64 = 1000.0;

/// What a tool returns: JSON, a PNG for `screenshot`, and whether it failed
/// (load or check errors; the JSON says why).
pub struct Output {
    pub json: Json,
    pub png: Option<Vec<u8>>,
    pub error: bool,
}

impl Output {
    fn ok(json: Json) -> Output {
        Output { json, png: None, error: false }
    }
}

pub struct Session {
    allowed: Vec<PathBuf>,
    fonts: SharedFonts,
    ui: Option<Ui>,
    now: f64,
    cpu: Option<CpuRenderer>,
}

fn parse(s: String) -> Json {
    serde_json::from_str(&s).unwrap_or(Json::Null)
}

/// JSON into a UI value; a `#rrggbb[aa]` string becomes a colour when the
/// value it replaces is one.
pub(crate) fn to_value(j: &Json, was: Option<&Value>) -> Value {
    match j {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::Num(n.as_f64().unwrap_or(0.0)),
        Json::String(s) => match (was, hex(s)) {
            (Some(Value::Color(_)), Some(c)) => Value::Color(c),
            _ => Value::Str(s.clone()),
        },
        Json::Array(a) => {
            let item = match was {
                Some(Value::List(l)) => l.first(),
                _ => None,
            };
            Value::List(Rc::new(a.iter().map(|x| to_value(x, item)).collect()))
        }
        Json::Object(_) => Value::None,
    }
}

fn hex(s: &str) -> Option<crate::core::Color> {
    let h = s.strip_prefix('#')?;
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(crate::core::Color::hex(v)),
        8 => Some(crate::core::Color::rgba((v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8)),
        _ => None,
    }
}

fn num(args: &Json, k: &str) -> Result<f64, String> {
    args[k].as_f64().ok_or_else(|| format!("`{k}` (number) is required"))
}

fn text<'a>(args: &'a Json, k: &str) -> Result<&'a str, String> {
    args[k].as_str().ok_or_else(|| format!("`{k}` (string) is required"))
}

/// Standard base64 (for images in MCP results).
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

impl Session {
    /// `allowed`: folders `.gp` files and the files they use may come from.
    pub fn new(allowed: &[PathBuf]) -> Result<Session, String> {
        let mut dirs = vec![];
        for a in allowed {
            dirs.push(a.canonicalize().map_err(|e| format!("allowed folder {}: {e}", a.display()))?);
        }
        if dirs.is_empty() {
            return Err("no allowed folder".into());
        }
        Ok(Session { allowed: dirs, fonts: shared_fonts()?, ui: None, now: 0.0, cpu: None })
    }

    /// The tools with their JSON input schemas (MCP `tools/list`).
    pub fn tools() -> Json {
        let obj = |props: Json, req: &[&str]| json!({"type": "object", "properties": props, "required": req});
        let s = |d: &str| json!({"type": "string", "description": d});
        let n = |d: &str| json!({"type": "number", "description": d});
        let xy = || obj(json!({"x": n("x in screen pixels"), "y": n("y in screen pixels")}), &["x", "y"]);
        json!([
            {"name": "load", "description": "Load a .gp file (inside the allowed folders) and show a screen, then run it for 1000 ms so enter motions settle. Returns the screens, size, themes and the screen's values, or the load errors (file:line:col, message, hint).",
             "inputSchema": obj(json!({"path": s("the .gp file; relative to the first allowed folder"), "screen": s("screen name; default the first"), "theme": s("theme name; default the first"), "strings": s("strings table (translation); default the first"),
                 "display": {"type": "array", "items": {"type": "number"}, "description": "[w, h]: the display size a `size: fill` screen takes (default 800 x 480)"},
                 "scale": n("draw the screen this many times its size (screenshots); input stays in screen units; default 1")}), &["path"])},
            {"name": "show", "description": "Show another screen of the loaded files.",
             "inputSchema": obj(json!({"screen": s("screen name"), "transition": s("none (default), fade, slide, push or pop"), "ms": n("transition time, default 300")}), &["screen"])},
            {"name": "theme", "description": "Switch the theme; colours move in `ms` (default 0).",
             "inputSchema": obj(json!({"name": s("theme name"), "ms": n("ms")}), &["name"])},
            {"name": "strings", "description": "Switch the strings table (translation): every `$key` of it changes at once.",
             "inputSchema": obj(json!({"name": s("strings table name, e.g. `tr`")}), &["name"])},
            {"name": "set", "description": "Set an `in` or `out` value of the screen (JSON: number, bool, string, list; \"#rrggbb\" for a colour).",
             "inputSchema": obj(json!({"name": s("declared name"), "value": {"description": "the new value"}}), &["name", "value"])},
            {"name": "image", "description": "Set the app image `name` (what `image \"@name\"` shows) from a PNG or JPEG file inside the allowed folders, as an app does with camera or video frames.",
             "inputSchema": obj(json!({"name": s("image name, without @"), "path": s("PNG or JPEG file; relative to the first allowed folder")}), &["name", "path"])},
            {"name": "get", "description": "Read a declared value of the screen.",
             "inputSchema": obj(json!({"name": s("declared name")}), &["name"])},
            {"name": "pointer", "description": "Move the pointer, pressed or not. Returns the events the screen sent and its values.",
             "inputSchema": obj(json!({"x": n("x"), "y": n("y"), "down": {"type": "boolean", "description": "button held"}}), &["x", "y"])},
            {"name": "click", "description": "Press and release at a point. Returns events and values.", "inputSchema": xy()},
            {"name": "key", "description": "Send a key to the focused element: Tab, Shift+Tab, Enter, Space, Escape, ArrowLeft/Right/Up/Down, Home, End, Backspace, Delete, a character, Ctrl+A/C/X/V. `state`: \"down\" holds Enter or Space on a hold button until \"up\" (move time with `frame` between them). Returns events and values.",
             "inputSchema": obj(json!({"key": s("key name"), "state": s("down or up (optional)")}), &["key"])},
            {"name": "frame", "description": "Move the clock to `at` ms (or by `advance` ms) and update the screen: motions run on this clock.",
             "inputSchema": obj(json!({"at": n("absolute time in ms"), "advance": n("ms to add")}), &[])},
            {"name": "screenshot", "description": "The screen as a PNG image at the current time.", "inputSchema": obj(json!({}), &[])},
            {"name": "dump", "description": "The screen as JSON: values, theme and the element tree with kind, component and parameters, box [x,y,w,h], text, resolved properties, what each binding reads and input state.",
             "inputSchema": obj(json!({}), &[])},
            {"name": "lint", "description": "Problems on the screen as it is now: text-fit, contrast (WCAG AA), target-size (24 px), off-screen, image (an image with no picture), unused declarations.",
             "inputSchema": obj(json!({}), &[])},
        ])
    }

    fn ui(&mut self) -> Result<&mut Ui, String> {
        self.ui.as_mut().ok_or_else(|| "nothing loaded: call `load` first".to_string())
    }

    /// A path inside the allowed folders.
    fn resolve(&self, raw: &str) -> Result<PathBuf, String> {
        if raw.contains("://") {
            return Err("URLs are not allowed; give a file path".into());
        }
        let p = Path::new(raw);
        let p = if p.is_absolute() { p.to_path_buf() } else { self.allowed[0].join(p) };
        // outside by name: the same answer whether the file exists or not
        if !self.allowed.iter().any(|a| glidepane_lang::loader::lexical(&p).starts_with(a)) {
            return Err(format!("{raw} is outside the allowed folders"));
        }
        let c = p.canonicalize().map_err(|e| format!("cannot open {raw}: {e}"))?;
        if !self.allowed.iter().any(|a| c.starts_with(a)) {
            return Err(format!("{raw} is outside the allowed folders"));
        }
        Ok(c)
    }

    fn step(&mut self) -> Result<(), String> {
        let now = self.now;
        self.ui()?.frame(now);
        Ok(())
    }

    fn after_input(&mut self) -> Result<Output, String> {
        self.step()?;
        let ui = self.ui()?;
        let events = ui.take_events();
        Ok(Output::ok(json!({"events": events, "values": parse(ui.values_json())})))
    }

    /// Runs tool `name`. Err: the call itself was wrong (unknown tool,
    /// missing argument, nothing loaded).
    pub fn call(&mut self, name: &str, args: &Json) -> Result<Output, String> {
        match name {
            "load" => {
                let path = self.resolve(text(args, "path")?)?;
                if path.extension().is_none_or(|e| e != "gp") {
                    return Err("`load` reads .gp files only".into());
                }
                let screen = args["screen"].as_str();
                let mut ui = match Ui::load_in(&path, screen, self.fonts.clone(), Some(&self.allowed)) {
                    Ok(ui) => ui,
                    Err(e) => {
                        let errors = parse(glidepane_lang::errors_json(&e));
                        return Ok(Output { json: json!({"ok": false, "errors": errors}), png: None, error: true });
                    }
                };
                if let Some(s) = screen
                    && ui.current_screen() != s
                {
                    return Err(format!("no screen `{s}`; the files have: {}", ui.screen_names().join(", ")));
                }
                if let Some(t) = args["theme"].as_str()
                    && !ui.set_theme(t, 0.0)
                {
                    return Err(format!("no theme `{t}`; the files have: {}", ui.themes().join(", ")));
                }
                if let Some(t) = args["strings"].as_str()
                    && !ui.set_strings(t)
                {
                    return Err(format!("no strings `{t}`; the files have: {}", ui.strings_tables().join(", ")));
                }
                if !args["display"].is_null() {
                    let d = args["display"]
                        .as_array()
                        .filter(|a| a.len() == 2)
                        .and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?)));
                    let (w, h) = d.ok_or("`display` is [w, h]")?;
                    if !(w >= 1.0 && h >= 1.0 && w <= 8192.0 && h <= 8192.0) {
                        return Err("`display`: each side 1..8192".into());
                    }
                    if let Err(e) = ui.set_display(w, h) {
                        let errors = parse(glidepane_lang::errors_json(&e));
                        return Ok(Output { json: json!({"ok": false, "errors": errors}), png: None, error: true });
                    }
                }
                if !args["scale"].is_null() {
                    let k = args["scale"].as_f64().ok_or("`scale` is a number")?;
                    if !ui.set_scale(k) {
                        return Err(format!("scale {k}: 1/16..16, at most 8192 pixels a side"));
                    }
                }
                ui.frame(0.0);
                ui.frame(SETTLE_MS);
                self.now = SETTLE_MS;
                let out = json!({
                    "ok": true,
                    "screen": ui.current_screen(),
                    "screens": ui.screen_names(),
                    "size": [whole(ui.size().0), whole(ui.size().1)],
                    "scale": ui.scale(),
                    "themes": ui.themes(),
                    "theme": ui.theme(),
                    "strings_tables": ui.strings_tables(),
                    "strings": ui.strings(),
                    "values": parse(ui.values_json()),
                    "now": self.now,
                });
                self.ui = Some(ui);
                Ok(Output::ok(out))
            }
            "show" => {
                let screen = text(args, "screen")?;
                let ms = args["ms"].as_f64().unwrap_or(300.0);
                let t = match args["transition"].as_str().unwrap_or("none") {
                    "none" => Transition::None,
                    "fade" => Transition::Fade(ms),
                    "slide" => Transition::Slide(ms),
                    "push" => Transition::Push(ms),
                    "pop" => Transition::Pop(ms),
                    other => return Err(format!("unknown transition `{other}`: none, fade, slide, push or pop")),
                };
                let ui = self.ui()?;
                if !ui.show(screen, t) {
                    return Err(format!("no screen `{screen}`; the files have: {}", ui.screen_names().join(", ")));
                }
                if let Some(e) = ui.take_build_error() {
                    return Err(format!("screen `{screen}` was cut short: {e}"));
                }
                self.step()?;
                Ok(Output::ok(json!({"screen": screen, "values": parse(self.ui()?.values_json())})))
            }
            "theme" => {
                let t = text(args, "name")?;
                let ms = args["ms"].as_f64().unwrap_or(0.0);
                let ui = self.ui()?;
                if !ui.set_theme(t, ms) {
                    return Err(format!("no theme `{t}`; the files have: {}", ui.themes().join(", ")));
                }
                self.step()?;
                Ok(Output::ok(json!({"theme": t})))
            }
            "strings" => {
                let t = text(args, "name")?;
                let ui = self.ui()?;
                if !ui.set_strings(t) {
                    return Err(format!("no strings `{t}`; the files have: {}", ui.strings_tables().join(", ")));
                }
                self.step()?;
                Ok(Output::ok(json!({"strings": t})))
            }
            "set" => {
                let n = text(args, "name")?;
                let ui = self.ui()?;
                let v = to_value(&args["value"], ui.get(n).as_ref());
                if !ui.set(n, v) {
                    return Err(format!("the screen declares no `{n}`; see `values` of load or dump"));
                }
                self.step()?;
                Ok(Output::ok(json!({"name": n, "value": parse(self.ui()?.get_json(n).unwrap_or_default())})))
            }
            "image" => {
                let n = text(args, "name")?.trim_start_matches('@').to_string();
                let path = self.resolve(text(args, "path")?)?;
                let bytes = crate::ui::images::read_file(&path)?;
                let pm = crate::render::Pixmap::decode_image(&bytes, crate::ui::MAX_IMAGE_PIXELS)?;
                let (w, h) = (pm.width, pm.height);
                if !self.ui()?.set_image(&n, pm) {
                    return Err(format!("image `{n}` refused: at most 64 names"));
                }
                self.step()?;
                Ok(Output::ok(json!({"name": n, "size": [w, h]})))
            }
            "get" => {
                let n = text(args, "name")?;
                let v = self.ui()?.get_json(n).ok_or_else(|| format!("the screen declares no `{n}`"))?;
                Ok(Output::ok(json!({"name": n, "value": parse(v)})))
            }
            "pointer" => {
                let (x, y) = (num(args, "x")?, num(args, "y")?);
                let down = args["down"].as_bool().unwrap_or(false);
                self.ui()?.pointer(x, y, down);
                self.after_input()
            }
            "click" => {
                let (x, y) = (num(args, "x")?, num(args, "y")?);
                let ui = self.ui()?;
                ui.pointer(x, y, true);
                ui.pointer(x, y, false);
                self.after_input()
            }
            "key" => {
                let k = text(args, "key")?;
                match args["state"].as_str() {
                    None => self.ui()?.key(k),
                    Some("down") => self.ui()?.key_down(k),
                    Some("up") => self.ui()?.key_up(k),
                    Some(other) => return Err(format!("`state` is down or up, not `{other}`")),
                }
                self.after_input()
            }
            "frame" => {
                let to = match (args["at"].as_f64(), args["advance"].as_f64()) {
                    (Some(at), _) => at,
                    (None, Some(d)) => self.now + d,
                    _ => return Err("give `at` or `advance` (ms)".into()),
                };
                if to < self.now {
                    return Err(format!("time only moves forward: now is {} ms", self.now));
                }
                self.now = to;
                self.step()?;
                Ok(Output::ok(json!({"now": self.now})))
            }
            "screenshot" => {
                let now = self.now;
                let ui = self.ui.as_ref().ok_or("nothing loaded: call `load` first")?;
                let s = ui.scene();
                let mut pm = Pixmap::new(s.width, s.height);
                if self.cpu.is_none() {
                    self.cpu = Some(CpuRenderer::new(Fonts::inter()?, 0));
                }
                if let Some(cpu) = self.cpu.as_mut() {
                    cpu.render(s, &mut pm, &[s.full_rect()]);
                }
                let png = pm.encode_png().map_err(|e| e.to_string())?;
                Ok(Output {
                    json: json!({"width": s.width, "height": s.height, "now": now}),
                    png: Some(png),
                    error: false,
                })
            }
            "dump" => Ok(Output::ok(parse(self.ui()?.dump()))),
            "lint" => {
                let lints = parse(lints_json(&self.ui()?.lint()));
                let ok = lints.as_array().is_some_and(Vec::is_empty);
                Ok(Output { json: json!({"ok": ok, "lints": lints}), png: None, error: false })
            }
            other => Err(format!("unknown tool `{other}`")),
        }
    }
}

/// A number as an integer when it is whole (sizes read `[800, 480]`).
fn whole(v: f64) -> Json {
    if v.fract() == 0.0 && v.abs() < 1e15 { json!(v as i64) } else { json!(v) }
}
