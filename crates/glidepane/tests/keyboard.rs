//! The on-screen Keyboard and Keypad of crates/glidepane/kit/input.gp
//! typing into text fields (examples/guide/kit-keyboard.gp), the `key`
//! statement and `keep_focus`.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::{Path, PathBuf};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load_path(path: &Path) -> Ui {
    let mut ui = Ui::load(path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui
}

fn load() -> Ui {
    load_path(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/kit-keyboard.gp"))
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

/// Centre of the `nth` text element whose text is `label`, from the scene dump.
fn at(ui: &Ui, label: &str, nth: usize) -> (f64, f64) {
    let d = ui.dump();
    let needle = format!("\"text\":\"{label}\"");
    let pos = d.match_indices(&needle).map(|m| m.0).nth(nth).unwrap_or_else(|| panic!("no key {label:?} #{nth}"));
    let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
    let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
    (v[0] + v[2] / 2.0, v[1] + v[3] / 2.0)
}

fn click(ui: &mut Ui, (x, y): (f64, f64)) {
    ui.pointer(x, y, true);
    ui.pointer(x, y, false);
    ui.frame(0.0);
}

fn tap(ui: &mut Ui, label: &str) {
    let p = at(ui, label, 0);
    click(ui, p);
}

fn text(v: Option<Value>) -> String {
    v.map(|v| v.text()).unwrap_or_default()
}

#[test]
fn keyboard_and_keypad_type_into_the_focused_field() {
    let mut ui = load();
    click(&mut ui, (120.0, 56.0)); // the Operator field
    for _ in 0..4 {
        tap(&mut ui, "⌫");
    }
    assert_eq!(text(ui.get("name")), "");
    tap(&mut ui, "⇧");
    tap(&mut ui, "I"); // Turkish: shifted ı
    for k in ["ş", "ı", "k", "boşluk"] {
        tap(&mut ui, k);
    }
    tap(&mut ui, "4"); // the keypad types into the same field
    tap(&mut ui, "2");
    assert_eq!(text(ui.get("name")), "Işık 42", "shift is one-shot, focus stays on the field");
    // the gap between keys keeps the focus too
    click(&mut ui, (101.0, 340.0));
    tap(&mut ui, "ç");
    assert_eq!(text(ui.get("name")), "Işık 42ç");
    // digits page
    tap(&mut ui, "123");
    tap(&mut ui, "€");
    tap(&mut ui, "ABC");
    tap(&mut ui, "a");
    assert_eq!(text(ui.get("name")), "Işık 42ç€a");
    // a press on the screen elsewhere clears the focus: keys go nowhere
    click(&mut ui, (520.0, 230.0));
    tap(&mut ui, "q");
    assert_eq!(text(ui.get("name")), "Işık 42ç€a");
}

#[test]
fn enter_submits_and_shift_shows_capitals() {
    let mut ui = load();
    click(&mut ui, (420.0, 56.0)); // Quantity
    tap(&mut ui, "⌫");
    tap(&mut ui, "7");
    assert_eq!(text(ui.get("qty")), "47");
    let enter = at(&ui, "↵", 0); // the keypad's
    click(&mut ui, enter);
    assert_eq!(ui.take_events(), vec!["save".to_string()]);
    let enter = at(&ui, "↵", 1); // the keyboard's
    click(&mut ui, enter);
    assert_eq!(ui.take_events(), vec!["save".to_string()]);
    tap(&mut ui, "⇧");
    ui.frame(2000.0);
    assert_snapshot("keyboard_tr_shift", &draw(&ui), ARCH);
    tap(&mut ui, "Ğ");
    assert_eq!(text(ui.get("qty")), "47Ğ");
    tap(&mut ui, "ğ"); // shift was released
    assert_eq!(text(ui.get("qty")), "47Ğğ");
}

fn write(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gp-keyboard-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("s.gp");
    std::fs::write(&f, src).unwrap();
    f
}

#[test]
fn key_statement_and_keep_focus() {
    let f = write(
        "stmt",
        r#"use "@kit/theme.gp"
screen S {
  size: 300, 200; fill: $bg
  out t: string = ""
  out key: int = 0
  out seen: string = ""
  field t { at: 10, 10; size: 200, 30; on change: t = event.value }
  rect { at: 10, 60; size: 40, 40; fill: $panel; keep_focus: true; on click: { key "a"; key "Shift+ArrowLeft"; key "b"; key = key + 1 } }
  rect { at: 60, 60; size: 40, 40; fill: $panel; on click: key "x" }
  rect {
    at: 110, 60; size: 40, 40; fill: $panel; focusable: true
    on key: { seen = seen + event.key; key "z" }
  }
}
"#,
    );
    let mut ui = load_path(&f);
    click(&mut ui, (50.0, 25.0));
    click(&mut ui, (30.0, 80.0));
    assert_eq!(text(ui.get("t")), "b", "keys run in order: a, select it, b replaces it");
    assert_eq!(ui.get("key").map(|v| v.num()), Some(1.0), "a property named key is still assigned");
    click(&mut ui, (80.0, 80.0)); // no keep_focus: the field loses the focus first
    assert_eq!(text(ui.get("t")), "b");
    // a key sent while sent keys are delivered is dropped, so keys cannot loop:
    // q (the app's) sends z once; z's own `key "z"` is dropped
    click(&mut ui, (130.0, 80.0));
    ui.key("q");
    assert_eq!(text(ui.get("seen")), "qz");
}

#[test]
fn a_secret_field_shows_dots_and_is_not_copied() {
    let f = write(
        "secret",
        "use \"@kit\"\nscreen S {\n  size: 400, 120; fill: $bg\n  out pass: string = \"\"\n  \
         TextField { at: 20, 20; value: pass; label: \"Password\"; secret: true; on change: pass = event.value }\n}\n",
    );
    let mut ui = load_path(&f);
    click(&mut ui, (120.0, 56.0));
    for k in ["s", "3", "c", "r", "ö", "t"] {
        ui.key(k);
    }
    ui.frame(0.0);
    assert_eq!(text(ui.get("pass")), "s3cröt");
    let d = ui.dump();
    // drawn and dumped as dots; the value itself stays app data (`get`, `values`)
    assert!(d.contains("\"text\":\"••••••\"") && !d.contains("\"text\":\"s3cröt\""), "{d}");
    // the caret moves by character over the dots; copy and cut do nothing
    ui.key("Home");
    ui.key("Shift+End");
    ui.key("Ctrl+c");
    ui.key("Ctrl+x");
    ui.key("Shift+Ctrl+c");
    ui.key("Shift+Ctrl+x");
    assert_eq!(ui.clipboard(), "");
    assert_eq!(text(ui.get("pass")), "s3cröt");
    ui.key("End");
    ui.key("Backspace");
    ui.frame(0.0);
    assert_eq!(text(ui.get("pass")), "s3crö");
    assert!(ui.dump().contains("\"text\":\"•••••\""));
}
