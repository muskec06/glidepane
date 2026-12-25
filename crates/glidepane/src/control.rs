//! `glidepane run --stdin`: a program in any language drives the screen with
//! one JSON object per line on stdin, and reads the screen's events, one per
//! line, on stdout. The same operations as the MCP tools of the same names:
//!
//! ```text
//! {"set": {"temp": 21.5, "pump": true}}       values the screen declares
//! {"show": "Settings", "transition": "slide", "ms": 300}
//! {"theme": "light", "ms": 200}
//! {"strings": "tr"}
//! {"key": "Enter"}                            as a keyboard would send it
//! {"key": "Enter", "state": "down"}           held: "down", later "up"
//! {"image": "@camera", "path": "frame.jpg"}   a file in the screen's folder
//! ```
//!
//! Out: `{"event":"start"}`, or `{"event":"chosen","value":2}` for `emit
//! chosen(2)`; a line that cannot be applied gives `{"error":...,"line":N}`
//! and the rest of the line is not applied. Input is untrusted: lines past
//! [`MAX_LINE`] bytes are refused, files are read only inside the allowed
//! folders.

use crate::ui::{Transition, Ui, Value};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};

/// Longest control line read (an image path or a list of values).
pub const MAX_LINE: usize = 1 << 20;

/// Applies one control line to `ui`. `allowed`: folders `image` may read.
pub fn apply(ui: &mut Ui, line: &str, allowed: &[PathBuf]) -> Result<(), String> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(());
    }
    if line.len() > MAX_LINE {
        return Err(format!("line longer than {MAX_LINE} bytes"));
    }
    let j: Json = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"))?;
    let o = j.as_object().ok_or("expected an object, e.g. {\"set\": {\"name\": 1}}")?;
    let ms = o.get("ms").and_then(Json::as_f64).unwrap_or(0.0).clamp(0.0, 60_000.0);
    if let Some(v) = o.get("set") {
        let vals = v.as_object().ok_or("`set` takes an object of names and values")?;
        for (n, j) in vals {
            let v = crate::session::to_value(j, ui.get(n).as_ref());
            if !ui.set(n, v) {
                return Err(format!("the screen declares no `{n}`"));
            }
        }
    } else if let Some(v) = o.get("show") {
        let name = v.as_str().ok_or("`show` takes a screen name")?;
        let t = match o.get("transition").and_then(Json::as_str).unwrap_or("none") {
            "none" => Transition::None,
            "fade" => Transition::Fade(ms),
            "slide" => Transition::Slide(ms),
            "push" => Transition::Push(ms),
            "pop" => Transition::Pop(ms),
            other => return Err(format!("unknown transition `{other}`: none, fade, slide, push or pop")),
        };
        if !ui.show(name, t) {
            return Err(format!("no screen `{name}`; the files have: {}", ui.screen_names().join(", ")));
        }
        if let Some(e) = ui.take_build_error() {
            return Err(format!("screen `{name}` was cut short: {e}"));
        }
    } else if let Some(v) = o.get("strings") {
        let name = v.as_str().ok_or("`strings` takes a strings table name")?;
        if !ui.set_strings(name) {
            return Err(format!("no strings `{name}`; the files have: {}", ui.strings_tables().join(", ")));
        }
    } else if let Some(v) = o.get("theme") {
        let name = v.as_str().ok_or("`theme` takes a theme name")?;
        if !ui.set_theme(name, ms) {
            return Err(format!("no theme `{name}`; the files have: {}", ui.themes().join(", ")));
        }
    } else if let Some(v) = o.get("key") {
        let k = v.as_str().ok_or("`key` takes a key name, e.g. \"Enter\"")?;
        match o.get("state").and_then(Json::as_str) {
            None => ui.key(k),
            Some("down") => ui.key_down(k),
            Some("up") => ui.key_up(k),
            Some(other) => return Err(format!("`state` is down or up, not `{other}`")),
        }
    } else if let Some(v) = o.get("image") {
        let name = v.as_str().ok_or("`image` takes a name, e.g. \"@camera\"")?.trim_start_matches('@');
        let raw = o.get("path").and_then(Json::as_str).ok_or("`image` needs a `path`")?;
        let path = resolve(raw, allowed)?;
        let bytes = crate::ui::images::read_file(&path)?;
        let pm = crate::render::Pixmap::decode_image(&bytes, crate::ui::MAX_IMAGE_PIXELS)?;
        if !ui.set_image(name, pm) {
            return Err(format!("image `{name}` refused: at most 64 names"));
        }
    } else {
        return Err("expected one of set, show, theme, strings, key, image".into());
    }
    Ok(())
}

/// A path inside `allowed` (relative ones against the first folder).
fn resolve(raw: &str, allowed: &[PathBuf]) -> Result<PathBuf, String> {
    if raw.contains("://") {
        return Err("URLs are not allowed; give a file path".into());
    }
    let base = allowed.first().ok_or("no folder is allowed")?;
    let p = Path::new(raw);
    let p = if p.is_absolute() { p.to_path_buf() } else { base.join(p) };
    let outside = || format!("{raw} is outside the allowed folders");
    if !allowed.iter().any(|a| glidepane_lang::loader::lexical(&p).starts_with(a)) {
        return Err(outside());
    }
    let c = p.canonicalize().map_err(|e| format!("cannot open {raw}: {e}"))?;
    if !allowed.iter().any(|a| c.starts_with(a)) {
        return Err(outside());
    }
    Ok(c)
}

/// The stdout line of an emitted event.
pub fn event_line(ui: &Ui, name: &str, value: &Value) -> String {
    let n = serde_json::to_string(name).unwrap_or_default();
    match value {
        Value::None => format!("{{\"event\":{n}}}"),
        v => format!("{{\"event\":{n},\"value\":{}}}", ui.value_json(v)),
    }
}

/// The stdout line of a control line that failed.
pub fn error_line(line: u64, e: &str) -> String {
    format!("{{\"error\":{},\"line\":{line}}}", serde_json::to_string(e).unwrap_or_default())
}

/// Reads stdin on a thread: each line (or the error of a line too long) goes
/// to the returned receiver, and `wake` runs after each, so a loop that
/// waits on other things can look. The channel closes at end of input.
pub fn read_stdin(wake: impl Fn() + Send + 'static) -> std::sync::mpsc::Receiver<Result<String, String>> {
    use std::io::{BufRead, Read};
    let (tx, rx) = std::sync::mpsc::sync_channel(64);
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        let mut buf = Vec::new();
        loop {
            buf.clear();
            // at most MAX_LINE + 1 bytes of a line; the rest is skipped
            let n = match (&mut input).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            let item = if n > MAX_LINE && buf.last() != Some(&b'\n') {
                let mut skip = Vec::new();
                loop {
                    skip.clear();
                    match (&mut input).take(1 << 16).read_until(b'\n', &mut skip) {
                        Ok(0) | Err(_) => break,
                        Ok(_) if skip.last() == Some(&b'\n') => break,
                        Ok(_) => {}
                    }
                }
                Err(format!("line longer than {MAX_LINE} bytes"))
            } else {
                String::from_utf8(std::mem::take(&mut buf)).map_err(|_| "not UTF-8".to_string())
            };
            if tx.send(item).is_err() {
                break;
            }
            wake();
        }
        wake();
    });
    rx
}
