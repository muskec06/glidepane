//! phase-4/01c: runtime fixes from the pre-release review (wrapped text,
//! reload damage, screen changes, scroll range and speed, springs, checker
//! rules, field editing).

use glidepane::core::scene::{NodeKind, Walk};
use glidepane::demo;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Transition, Ui};
use std::path::PathBuf;
use std::time::Instant;

/// Writes `files` (name, source) to a fresh folder; returns the first one's path.
fn write(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gp-runtime-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (n, s) in files {
        std::fs::write(dir.join(n), s).unwrap();
    }
    dir.join(files[0].0)
}

fn try_load(tag: &str, src: &str) -> Result<Ui, String> {
    let path = write(tag, &[("main.gp", src)]);
    Ui::load(&path, None, demo::shared_fonts().unwrap())
        .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))
}

fn load(tag: &str, src: &str) -> Ui {
    let mut ui = try_load(tag, src).unwrap_or_else(|e| panic!("{e}"));
    ui.frame(0.0);
    ui
}

/// (text, lines) of every text node, in tree order.
fn texts(ui: &Ui) -> Vec<(String, u32)> {
    let mut out = vec![];
    ui.scene().walk(|_, n, _, w| {
        if let (NodeKind::Text { text, lines, .. }, Walk::Enter) = (&n.kind, w) {
            out.push((text.clone(), *lines));
        }
    });
    out
}

fn pixel(ui: &Ui, x: u32, y: u32) -> [u8; 4] {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm.pixel(x, y)
}

#[test]
fn wrapped_text_draws_its_lines_and_long_words_stay_in_the_box() {
    let ui = load(
        "wrap",
        r#"screen S {
  size: 300, 200; fill: #000000
  text "one two three four five six seven eight nine ten" { at: 10, 10; w: 120; wrap: true }
  text "one two three four five six seven eight nine ten" { at: 10, 90; w: 120; wrap: true; lines: 2 }
  text "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" { at: 10, 160; w: 100 }
}"#,
    );
    let t = texts(&ui);
    assert!(t[0].1 >= 3 && !t[0].0.ends_with('…'), "all lines, no cut: {:?}", t[0]);
    assert!(t[1].1 == 2 && t[1].0.ends_with('…'), "two lines, then an ellipsis: {:?}", t[1]);
    assert!(t[2].1 == 1 && t[2].0.ends_with('…'), "a long word is cut, not drawn past the box: {:?}", t[2]);
}

#[test]
fn reload_repaints_the_whole_screen() {
    let src = "screen S {\n  size: 200, 100; fill: #000000\n  rect { at: 10, 10; size: 20, 20; fill: #ff0000 }\n}\n";
    let path = write("repaint", &[("main.gp", src)]);
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap()).unwrap();
    ui.frame(0.0);
    assert!(ui.frame(16.0).is_empty());
    std::fs::write(&path, src.replace("#ff0000", "#00ff00")).unwrap();
    ui.reload(32.0).unwrap();
    let d = ui.frame(48.0);
    assert_eq!((d.len(), d[0].w, d[0].h), (1, 200, 100), "{d:?}");
    assert!(ui.frame(64.0).is_empty());
}

#[test]
fn a_use_added_by_a_failed_reload_is_watched() {
    let main = "screen S {\n  size: 100, 100; fill: #000000\n}\n";
    let path = write("use", &[("main.gp", main)]);
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap()).unwrap();
    std::fs::write(&path, format!("use \"extra.gp\"\n{main}")).unwrap();
    assert!(ui.files_changed());
    assert!(ui.reload(10.0).is_err(), "extra.gp is missing");
    assert!(!ui.files_changed(), "the broken state is reported once");
    std::fs::write(path.with_file_name("extra.gp"), "component Dot() rect { size: 4, 4 }\n").unwrap();
    assert!(ui.files_changed(), "creating the missing file is a change");
    ui.reload(20.0).unwrap();
}

const SCREENS: &str = r#"screen A {
  size: 100, 100; fill: #ff0000
  out typed: string = ""
  field typed { at: 10, 10; size: 80, 30; on change: typed = event.value }
}
screen B {
  size: 100, 100; fill: #00ff00
}"#;

#[test]
fn show_without_transition_ends_a_running_one() {
    let mut ui = load("show", SCREENS);
    ui.show("B", Transition::Fade(300.0));
    ui.frame(100.0);
    ui.show("A", Transition::None);
    ui.frame(150.0);
    ui.frame(1000.0);
    assert_eq!(pixel(&ui, 95, 95), [255, 0, 0, 255], "A shown, fully");
}

#[test]
fn show_drops_the_focus_of_the_screen_left() {
    let mut ui = load("focus", SCREENS);
    ui.pointer(50.0, 25.0, true);
    ui.pointer(50.0, 25.0, false);
    ui.key("x");
    assert_eq!(ui.get("typed").map(|v| v.text()), Some("x".into()));
    ui.show("B", Transition::None);
    ui.key("y");
    assert_eq!(ui.get("typed").map(|v| v.text()), Some("x".into()), "B has no focus: the key goes nowhere");
}

const LIST: &str = r#"screen S {
  size: 200, 200; fill: #000000
  in n: int = 20
  scroll {
    at: 0, 0; size: 200, 100
    column { w: 200; repeat i in n { rect { size: 200, 20; fill: #ffffff } } }
  }
}"#;

#[test]
fn scroll_offset_follows_content_that_shrinks() {
    let mut ui = load("shrink", LIST);
    ui.wheel(100.0, 50.0, 0.0, 10_000.0);
    ui.frame(16.0);
    let (off, max) = ui.scroll_offset(0).unwrap();
    assert_eq!((off, max), (300.0, 300.0));
    ui.set("n", 6.0);
    ui.frame(32.0);
    assert_eq!(ui.scroll_offset(0).unwrap(), (20.0, 20.0));
}

/// Drags the list up by 60 px in 3 moves 16 ms apart, holds `hold` ms,
/// releases; returns the offset at release and 500 ms later. `frames`:
/// a frame between events (else only `Ui::at`, like an on-demand host).
fn fling(hold: f64, frames: bool) -> (f64, f64) {
    let mut ui = load("fling", LIST);
    let mut t = 0.0;
    let mut step = |ui: &mut Ui, ms: f64| {
        t += ms;
        if frames {
            ui.frame(t);
        } else {
            ui.at(t);
        }
    };
    step(&mut ui, 16.0);
    ui.pointer(100.0, 90.0, true);
    for y in [70.0, 50.0, 30.0] {
        step(&mut ui, 16.0);
        ui.pointer(100.0, y, true);
    }
    step(&mut ui, hold.max(1.0));
    ui.pointer(100.0, 30.0, false);
    let at_release = ui.scroll_offset(0).unwrap().0;
    ui.frame(t + 500.0);
    (at_release, ui.scroll_offset(0).unwrap().0)
}

#[test]
fn release_after_a_hold_does_not_fling() {
    let (a, b) = fling(1.0, true);
    assert!(b > a + 20.0, "a quick release flings: {a} -> {b}");
    let (a, b) = fling(300.0, true);
    assert_eq!(a, b, "held still before release: no fling");
    let (a, b) = fling(1.0, false);
    assert!(b > a + 20.0, "event times from `at` give the drag its speed: {a} -> {b}");
}

#[test]
fn checker_rules_for_animate_and_component_events() {
    let e = try_load(
        "anim-in",
        "screen S {\n  size: 100, 100\n  in v: float = 0\n  animate v: 200ms\n  rect { size: v, 10 }\n}\n",
    )
    .err()
    .unwrap_or_default();
    assert!(e.contains("`in`/`out` value"), "{e}");
    let e = try_load(
        "spring",
        "screen S {\n  size: 100, 100\n  prop w: float = 10\n  animate w: spring(2000000, 22)\n  rect { size: w, 10 }\n}\n",
    )
    .err()
    .unwrap_or_default();
    assert!(e.contains("spring stiffness"), "{e}");
    let mut ui = load(
        "pane",
        r#"component Pane() scroll {
  size: 100, 100
  column { repeat i in 10 { rect { size: 100, 30; fill: #ffffff } } }
}
screen S {
  size: 100, 100; fill: #000000
  out v: float = 0
  Pane { on change: v = event.value }
}"#,
    );
    ui.wheel(50.0, 50.0, 0.0, 40.0);
    ui.frame(16.0);
    assert!(ui.get("v").unwrap().num() > 0.0, "`on change` of a scroll-based component runs");
}

#[test]
fn caret_placement_in_a_long_field_is_fast() {
    let text = "word ".repeat(400);
    let src = format!(
        "screen S {{\n  size: 400, 100; fill: #000000\n  out t: string = \"{text}\"\n  field t {{ at: 0, 0; size: 400, 40; on change: t = event.value }}\n}}\n"
    );
    let mut ui = load("long", &src);
    let start = Instant::now();
    for x in [10.0, 200.0, 390.0] {
        ui.pointer(x, 20.0, true);
        ui.pointer(x, 20.0, false);
    }
    let ms = start.elapsed().as_secs_f64() * 1e3;
    // was over 300 ms per click at 2000 chars (one shaping per char)
    assert!(ms < 1000.0, "3 clicks took {ms:.0} ms");
}

#[test]
fn field_keys_move_by_grapheme() {
    let src = "screen S {\n  size: 300, 100; fill: #000000\n  out t: string = \"ae\u{301}x\"\n  field t { at: 0, 0; size: 300, 40; on change: t = event.value }\n}\n";
    let mut ui = load("graph", src);
    ui.pointer(299.0, 20.0, true);
    ui.pointer(299.0, 20.0, false);
    ui.key("Backspace");
    ui.key("Backspace");
    assert_eq!(ui.get("t").map(|v| v.text()), Some("a".into()), "e + accent goes with one Backspace");
    ui.key("\u{1f44d}\u{1f3fd}");
    assert_eq!(ui.get("t").map(|v| v.text()), Some("a\u{1f44d}\u{1f3fd}".into()));
    ui.key("Backspace");
    assert_eq!(ui.get("t").map(|v| v.text()), Some("a".into()));
}
