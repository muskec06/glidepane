//! phase-2/03a: the display components of crates/glidepane/kit/display.gp
//! (headless), with snapshots of their states and fixed-time motion.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;
use std::rc::Rc;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/display.gp");
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(1000.0);
    ui
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

fn click(ui: &mut Ui, x: f64, y: f64) {
    ui.pointer(x, y, true);
    ui.pointer(x, y, false);
}

fn num(ui: &Ui, name: &str) -> f64 {
    ui.get(name).map(|v| v.num()).unwrap_or(f64::NAN)
}

fn lines(n: usize) -> Value {
    Value::List(Rc::new((1..=n).map(|i| Value::Str(format!("Line {i}"))).collect()))
}

#[test]
fn rest_snapshot() {
    let ui = load();
    assert_snapshot("display_rest", &draw(&ui), ARCH);
}

#[test]
fn tabs_by_pointer_and_keys() {
    let mut ui = load();
    click(&mut ui, 20.0 + 120.0 + 60.0, 35.0);
    assert_eq!(num(&ui, "tab"), 1.0);
    ui.key("Tab"); // Tabs is the first focusable element
    ui.key("ArrowRight");
    assert_eq!(num(&ui, "tab"), 2.0);
    ui.key("ArrowRight"); // stays on the last tab
    assert_eq!(num(&ui, "tab"), 2.0);
    ui.key("ArrowLeft");
    assert_eq!(num(&ui, "tab"), 1.0);
    ui.frame(1600.0);
    assert_snapshot("display_tab1_focused", &draw(&ui), ARCH);
}

#[test]
fn list_follows_its_items_and_selects() {
    let mut ui = load();
    click(&mut ui, 600.0, 70.0 + 56.0 + 26.0); // row 1
    assert_eq!(num(&ui, "line"), 1.0);
    // two rows more: they enter staggered (40 ms apart)
    ui.set("lines", lines(5));
    ui.frame(1000.0);
    ui.frame(1100.0);
    assert_snapshot("display_list_added_t100", &draw(&ui), ARCH);
    ui.frame(2000.0);
    click(&mut ui, 600.0, 70.0 + 4.0 * 56.0 + 26.0); // row 4, new
    assert_eq!(num(&ui, "line"), 4.0);
    // fewer items: the rows past the end leave and take no clicks
    ui.set("lines", lines(2));
    ui.frame(2100.0);
    ui.frame(3000.0);
    click(&mut ui, 600.0, 70.0 + 3.0 * 56.0 + 26.0);
    assert_eq!(num(&ui, "line"), 4.0, "a removed row takes no input");
    assert_snapshot("display_list_two", &draw(&ui), ARCH);
}

#[test]
fn progress_eases_and_busy_loops() {
    let mut ui = load();
    ui.set("done", 0.9);
    ui.frame(1000.0); // the motion starts with the frame that sees the change
    ui.frame(1150.0); // half of 300 ms
    assert_snapshot("display_progress_t150", &draw(&ui), ARCH);
    ui.frame(1400.0);
    let d = ui.frame(1500.0);
    assert!(d.is_empty(), "nothing moves once the bar is there: {d:?}");
    ui.set("busy", true);
    ui.frame(2000.0);
    assert!(!ui.frame(2300.0).is_empty(), "the busy band moves every frame");
    assert!(!ui.frame(2316.0).is_empty());
    assert_snapshot("display_busy_t2316", &draw(&ui), ARCH);
}

#[test]
fn card_lifts_on_hover_and_gauge_turns_danger() {
    let mut ui = load();
    ui.pointer(150.0, 380.0, false);
    ui.set("load", 0.95);
    ui.frame(1000.0);
    ui.frame(1075.0); // card lift half way
    ui.frame(3000.0);
    ui.frame(3300.0); // the tone follows the value with 200 ms
    assert_snapshot("display_hover_danger", &draw(&ui), ARCH);
}
