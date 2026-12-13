//! Frames of Glidepane screens for the promo videos, drawn by Glidepane at
//! `scale` (crisp at 1080p): `promo-frames shots.json OUT_DIR`.
//! A shot: {"name","file","screen"?,"theme"?,"scale","fps","ms","events":[...]}
//! with events {"at":ms, "set":{name:value}} | {"at", "click":[x,y]} |
//! {"at", "drag":[x0,y0,x1,y1,ms]} | {"at", "theme":name, "fade":ms} |
//! {"at", "show":screen, "go":"push"|"pop"|"fade"|"none"} | {"at", "key":name}.
//! {"at", "down":[x,y]} / {"at", "up":[x,y]} (a press held between them) |
//! {"at", "skip":ms} (app time runs ms ahead without frames: a jump cut).
//! {"at", "tap":"Label", "nth"?, "dx"?, "dy"?} clicks the centre of the element
//! whose text is Label (plus dx, dy); {"at", "hold":"Label", "ms":d} holds it.
//! Taps are written to out/<name>/taps.js for the video's touch marks.
//! "app": an example app from crates/glidepane/examples/apps runs behind the
//! screen; "display":[w,h] sizes a `size: fill` screen.
//! "ms": 0 gives one still. Frames are out/<name>/0000.png ...
use glidepane::core::kurbo::Affine;
use glidepane::core::scene::{NodeKind, Scene, Walk};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Transition, Ui, Value};
use serde_json::Value as J;
use std::path::Path;

#[path = "../../../../../crates/glidepane/examples/apps/charger.rs"]
#[allow(dead_code)]
mod charger;
#[path = "../../../../../crates/glidepane/examples/apps/intercom.rs"]
#[allow(dead_code)]
mod intercom;
#[path = "../../../../../crates/glidepane/examples/apps/kiosk.rs"]
#[allow(dead_code)]
mod kiosk;
#[path = "../../../../../crates/glidepane/examples/apps/pump.rs"]
#[allow(dead_code)]
mod pump;
#[path = "../../../../../crates/glidepane/examples/apps/thermostat.rs"]
#[allow(dead_code)]
mod thermostat;

fn val(j: &J) -> Value {
    match j {
        J::Bool(b) => (*b).into(),
        J::Number(n) => n.as_f64().unwrap_or(0.0).into(),
        J::String(s) => s.as_str().into(),
        J::Array(a) if a.iter().all(J::is_number) => a.iter().map(|x| x.as_f64().unwrap()).collect::<Vec<f64>>().into(),
        J::Array(a) => a.iter().map(val).collect::<Vec<Value>>().into(),
        _ => Value::None,
    }
}

/// A copy of `src` scaled by `k` (Scene has no root transform of its own).
fn scaled(src: &Scene, k: f64) -> Scene {
    let mut out = Scene::new((src.width as f64 * k) as u32, (src.height as f64 * k) as u32, src.background);
    let top = out.group(Scene::ROOT, Affine::scale(k));
    let mut stack = vec![top];
    let mut first = true;
    src.walk(|_, n, _, w| {
        let parent = *stack.last().unwrap();
        match (&n.kind, w) {
            (NodeKind::Group { .. }, Walk::Enter) if first => first = false, // the source root
            (NodeKind::Group { .. }, Walk::Enter) => stack.push(out.add(parent, n.kind.clone())),
            (NodeKind::Group { .. }, Walk::Leave) => {
                if stack.len() > 1 {
                    stack.pop();
                }
            }
            (_, Walk::Enter) => {
                out.add(parent, n.kind.clone());
            }
            _ => {}
        }
    });
    out
}

/// Centre of the `nth` element whose text is `label`, from the scene dump.
fn find(ui: &Ui, label: &str, nth: usize) -> Option<(f64, f64)> {
    let d = ui.dump();
    let needle = format!("\"text\":{}", serde_json::to_string(label).unwrap());
    let pos = d.match_indices(&needle).map(|m| m.0).nth(nth)?;
    let b = d[..pos].rfind("\"box\":[")? + 7;
    let v: Vec<f64> = d[b..b + d[b..].find(']')?].split(',').filter_map(|s| s.parse().ok()).collect();
    Some((v[0] + v[2] / 2.0, v[1] + v[3] / 2.0))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let spec: J = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let out_dir = Path::new(&a[2]);
    let fonts = glidepane::demo::shared_fonts().unwrap();
    let only = a.get(3);
    // PROMO_DRY=1: play the shots without drawing (to check events and values)
    let dry = std::env::var("PROMO_DRY").is_ok();
    for s in spec.as_array().unwrap() {
        let name = s["name"].as_str().unwrap();
        if only.is_some_and(|o| o != name) {
            continue;
        }
        let mut ui = Ui::load(Path::new(s["file"].as_str().unwrap()), s["screen"].as_str(), fonts.clone())
            .unwrap_or_else(|e| panic!("{name}: {}", e[0]));
        if let Some(t) = s["theme"].as_str() {
            ui.set_theme(t, 0.0);
        }
        if let Some(d) = s["display"].as_array() {
            ui.set_display(d[0].as_f64().unwrap(), d[1].as_f64().unwrap()).unwrap();
        }
        match s["app"].as_str() {
            Some("pump") => pump::setup(&mut ui),
            Some("kiosk") => kiosk::setup(&mut ui),
            Some("charger") => charger::setup(&mut ui),
            Some("thermostat") => thermostat::setup(&mut ui),
            Some("intercom") => intercom::setup(&mut ui),
            Some(a) => panic!("{name}: no app {a}"),
            None => {}
        }
        let k = s["scale"].as_f64().unwrap_or(2.0);
        let fps = s["fps"].as_f64().unwrap_or(30.0);
        let ms = s["ms"].as_f64().unwrap_or(0.0);
        let t0 = s["start"].as_f64().unwrap_or(600.0); // after enter animations
        let mut events: Vec<J> = s["events"].as_array().cloned().unwrap_or_default();
        events.sort_by(|x, y| x["at"].as_f64().partial_cmp(&y["at"].as_f64()).unwrap());
        let mut drags: Vec<(f64, f64, f64, f64, f64, f64)> = vec![]; // start, x0,y0,x1,y1,dur
        let mut ups: Vec<(f64, f64, f64)> = vec![]; // shot time, x, y
        let mut taps: Vec<[f64; 4]> = vec![]; // shot s, x, y, hold s
        let dir = out_dir.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let mut cpu = CpuRenderer::new(Fonts::inter().unwrap(), 0);
        // app time runs in 60 Hz frames before the first picture, as on a display
        let mut tt = 0.0;
        while tt < t0 {
            ui.frame(tt);
            tt += 1000.0 / 60.0;
        }
        ui.frame(t0);
        let mut skipped = 0.0;
        let n = if ms > 0.0 { (ms / 1000.0 * fps).round() as usize } else { 1 };
        let mut ei = 0;
        for f in 0..n {
            let shot = t0 + f as f64 * 1000.0 / fps;
            let mut now = shot + skipped;
            while ei < events.len() && events[ei]["at"].as_f64().unwrap() + t0 <= shot {
                let e = &events[ei];
                if let Some(ms) = e["skip"].as_f64() {
                    let end = now + ms;
                    while now < end {
                        now = (now + 1000.0 / 60.0).min(end);
                        ui.frame(now);
                    }
                    skipped += ms;
                }
                if let Some(c) = e["down"].as_array() {
                    ui.at(now);
                    ui.pointer(c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), true);
                }
                if let Some(c) = e["up"].as_array() {
                    ui.at(now);
                    ui.pointer(c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), false);
                }
                ui.at(now);
                if let Some(m) = e["set"].as_object() {
                    for (k2, v) in m {
                        ui.set(k2, val(v));
                    }
                }
                if let Some(c) = e["click"].as_array() {
                    let (x, y) = (c[0].as_f64().unwrap(), c[1].as_f64().unwrap());
                    ui.pointer(x, y, true);
                    ui.pointer(x, y, false);
                    taps.push([(shot - t0) / 1000.0, x, y, 0.0]);
                }
                for (key, hold) in [("tap", false), ("hold", true)] {
                    if let Some(l) = e[key].as_str() {
                        let nth = e["nth"].as_u64().unwrap_or(0) as usize;
                        let (x, y) = find(&ui, l, nth).unwrap_or_else(|| panic!("{name}: no {l:?} at {}", e["at"]));
                        let (x, y) = (x + e["dx"].as_f64().unwrap_or(0.0), y + e["dy"].as_f64().unwrap_or(0.0));
                        ui.pointer(x, y, true);
                        if hold {
                            let d = e["ms"].as_f64().unwrap_or(1500.0);
                            ups.push((shot + d, x, y));
                            taps.push([(shot - t0) / 1000.0, x, y, d / 1000.0]);
                        } else {
                            ui.pointer(x, y, false);
                            taps.push([(shot - t0) / 1000.0, x, y, 0.0]);
                        }
                    }
                }
                if let Some(d) = e["drag"].as_array() {
                    let v: Vec<f64> = d.iter().map(|x| x.as_f64().unwrap()).collect();
                    ui.pointer(v[0], v[1], true);
                    drags.push((now, v[0], v[1], v[2], v[3], v[4]));
                }
                if let Some(t) = e["theme"].as_str() {
                    ui.set_theme(t, e["fade"].as_f64().unwrap_or(300.0));
                }
                if let Some(sc) = e["show"].as_str() {
                    let d = e["ms"].as_f64().unwrap_or(350.0);
                    let tr = match e["go"].as_str() {
                        Some("push") => Transition::Push(d),
                        Some("pop") => Transition::Pop(d),
                        Some("fade") => Transition::Fade(d),
                        _ => Transition::None,
                    };
                    ui.show(sc, tr);
                }
                if let Some(kk) = e["key"].as_str() {
                    ui.key(kk);
                }
                if let Some(p) = e["hover"].as_array() {
                    ui.pointer(p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), false);
                }
                ei += 1;
            }
            ups.retain(|&(at, x, y)| {
                if at <= shot {
                    ui.at(now);
                    ui.pointer(x, y, false);
                }
                at > shot
            });
            drags.retain(|&(st, x0, y0, x1, y1, d)| {
                let kq = ((now - st) / d).clamp(0.0, 1.0);
                ui.at(now);
                ui.pointer(x0 + (x1 - x0) * kq, y0 + (y1 - y0) * kq, kq < 1.0);
                kq < 1.0
            });
            ui.frame(now);
            if dry {
                continue;
            }
            let sc = scaled(ui.scene(), k);
            let mut pm = Pixmap::new(sc.width, sc.height);
            cpu.render(&sc, &mut pm, &[sc.full_rect()]);
            std::fs::write(dir.join(format!("{f:04}.png")), pm.encode_png().unwrap()).unwrap();
        }
        let (w, h) = ui.size();
        std::fs::write(
            dir.join("taps.js"),
            format!(
                "(window.TAPS=window.TAPS||{{}})[{name:?}]={{size:[{w},{h}],taps:{}}};\n",
                serde_json::to_string(&taps).unwrap()
            ),
        )
        .unwrap();
        for v in s["print"].as_array().into_iter().flatten() {
            let v = v.as_str().unwrap();
            println!("  {v} = {}", ui.get(v).map_or("?".into(), |x| x.text()));
        }
        println!("{name}: {n} frames");
    }
}
