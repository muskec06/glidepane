//! `glidepane run --stdin`: control lines applied to a screen, events with
//! their values, and untrusted lines refused.

use glidepane::control::{apply, error_line, event_line};
use glidepane::demo;
use glidepane::ui::{Ui, Value};
use std::path::PathBuf;

fn screen(dir: &std::path::Path) -> Ui {
    std::fs::write(
        dir.join("c.gp"),
        "use \"@kit\"\nscreen A {\n  size: 200, 100; fill: $bg\n  event picked\n  in temp: float = 1\n  in names: list<string> = []\n  \
         rect { at: 0, 0; size: 200, 100; on click: emit picked(temp * 2) }\n  image \"@cam\" { at: 0, 0; size: 10, 10 }\n}\n\
         screen B {\n  size: 200, 100; fill: $bg\n}\n",
    )
    .unwrap();
    Ui::load(&dir.join("c.gp"), None, demo::shared_fonts().unwrap()).unwrap_or_else(|e| panic!("{e:?}"))
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gp-control-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.canonicalize().unwrap()
}

#[test]
fn lines_set_show_theme_key() {
    let d = tmp("set");
    let mut ui = screen(&d);
    let allowed = vec![d.clone()];
    apply(&mut ui, r#"{"set": {"temp": 21.5, "names": ["a", "b"]}}"#, &allowed).unwrap();
    assert_eq!(ui.get("temp"), Some(Value::Num(21.5)));
    assert_eq!(ui.get_json("names").unwrap(), r#"["a","b"]"#);
    apply(&mut ui, r#"{"theme": "light", "ms": 100}"#, &allowed).unwrap();
    apply(&mut ui, r#"{"key": "Tab"}"#, &allowed).unwrap();
    apply(&mut ui, "", &allowed).unwrap();
    apply(&mut ui, r#"{"show": "B", "transition": "fade", "ms": 50}"#, &allowed).unwrap();
    assert_eq!(ui.current_screen(), "B");
}

#[test]
fn events_carry_their_values() {
    let d = tmp("ev");
    let mut ui = screen(&d);
    ui.set("temp", 4.0);
    ui.frame(0.0);
    let seen = std::rc::Rc::new(std::cell::Cell::new(0.0));
    let s = seen.clone();
    ui.on("picked", move |ui| s.set(ui.event_value().map_or(-1.0, Value::num)));
    ui.pointer(50.0, 50.0, true);
    ui.pointer(50.0, 50.0, false);
    ui.frame(16.0);
    assert_eq!(seen.get(), 8.0, "the callback reads the value");
    let ev = ui.take_emitted();
    assert_eq!(ev.len(), 1);
    assert_eq!(event_line(&ui, &ev[0].0, &ev[0].1), r#"{"event":"picked","value":8}"#);
    assert_eq!(event_line(&ui, "start", &Value::None), r#"{"event":"start"}"#);
    assert_eq!(error_line(3, "no \"x\""), r#"{"error":"no \"x\"","line":3}"#);
}

#[test]
fn bad_lines_are_refused() {
    let d = tmp("bad");
    let mut ui = screen(&d);
    let allowed = vec![d.clone()];
    for (line, says) in [
        ("{", "not JSON"),
        ("[1]", "expected an object"),
        (r#"{"set": {"nope": 1}}"#, "declares no `nope`"),
        (r#"{"show": "Z"}"#, "no screen `Z`"),
        (r#"{"show": "B", "transition": "spin"}"#, "unknown transition"),
        (r#"{"theme": "neon"}"#, "no theme `neon`"),
        (r#"{"image": "@cam", "path": "/etc/passwd"}"#, "outside the allowed folders"),
        (r#"{"image": "@cam", "path": "../x.png"}"#, "outside the allowed folders"),
        (r#"{"image": "@cam", "path": "http://example.com/a.png"}"#, "URLs are not allowed"),
        (r#"{"image": "@cam", "path": "missing.png"}"#, "cannot open"),
        (r#"{"fly": 1}"#, "expected one of"),
    ] {
        let e = apply(&mut ui, line, &allowed).unwrap_err();
        assert!(e.contains(says), "{line}: {e}");
    }
    let long = format!("{{\"key\": \"{}\"}}", "a".repeat(glidepane::control::MAX_LINE));
    assert!(apply(&mut ui, &long, &allowed).unwrap_err().contains("longer than"));
}

#[test]
fn image_lines_read_files_in_the_folder() {
    let d = tmp("img");
    let mut ui = screen(&d);
    let mut pm = glidepane::render::Pixmap::new(4, 4);
    pm.data.fill(200);
    std::fs::write(d.join("f.png"), pm.encode_png().unwrap()).unwrap();
    apply(&mut ui, r#"{"image": "@cam", "path": "f.png"}"#, std::slice::from_ref(&d)).unwrap();
    assert!(ui.lint().iter().all(|l| l.rule != "image"), "the app image is set");
}

#[test]
fn zero_padded_numbers() {
    use glidepane::ui::fmt_padded;
    assert_eq!(fmt_padded(7.0, None, Some(2)), "07");
    assert_eq!(fmt_padded(7.6, None, Some(2)), "08");
    assert_eq!(fmt_padded(123.0, None, Some(2)), "123");
    assert_eq!(fmt_padded(-3.0, None, Some(3)), "-003");
    assert_eq!(fmt_padded(-0.4, None, Some(2)), "00");
    assert_eq!(fmt_padded(4.256, Some(2), Some(3)), "004.26");
    assert_eq!(fmt_padded(2.5, Some(1), None), "2.5");
    let d = tmp("pad");
    std::fs::write(
        d.join("t.gp"),
        "screen T {\n  size: 100, 40\n  in h: int = 7\n  in m: int = 5\n  text \"{h:02}:{m:02} {m * 1.5:03.1} {h > 1 ? 1 : 2}\" { at: 0, 0 }\n}\n",
    )
    .unwrap();
    let mut ui = Ui::load(&d.join("t.gp"), None, demo::shared_fonts().unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
    ui.frame(0.0);
    assert!(ui.dump().contains("07:05 007.5 1"), "{}", ui.dump());
}
