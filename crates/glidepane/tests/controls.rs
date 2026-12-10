//! phase-2/02a: the input components of examples/ui/kit/input.gp driven by
//! the pointer (headless), with snapshots of their states.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/controls.gp");
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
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

fn num(v: Option<Value>) -> f64 {
    v.map(|v| v.num()).unwrap_or(f64::NAN)
}

#[test]
fn buttons_count_clicks_and_disabled_ignores_them() {
    let mut ui = load();
    click(&mut ui, 76.0, 40.0);
    click(&mut ui, 76.0, 40.0);
    assert_eq!(num(ui.get("clicks")), 2.0);
    assert_eq!(ui.take_events(), vec!["start".to_string(), "start".to_string()]);
    click(&mut ui, 200.0, 40.0); // disabled
    assert_eq!(num(ui.get("clicks")), 2.0, "a disabled button takes no input");
}

#[test]
fn toggle_checkbox_radio_send_their_new_state() {
    let mut ui = load();
    click(&mut ui, 30.0, 92.0);
    assert_eq!(ui.get("pump"), Some(Value::Bool(true)));
    click(&mut ui, 30.0, 92.0);
    assert_eq!(ui.get("pump"), Some(Value::Bool(false)));
    click(&mut ui, 30.0, 130.0);
    assert_eq!(ui.get("log"), Some(Value::Bool(false)));
    click(&mut ui, 170.0, 170.0);
    assert_eq!(num(ui.get("unit")), 1.0);
    click(&mut ui, 30.0, 170.0);
    assert_eq!(num(ui.get("unit")), 0.0);
    assert!(ui.take_events().is_empty(), "component events stay inside the screen");
}

#[test]
fn slider_follows_press_and_drag_outside_its_box() {
    let mut ui = load();
    ui.pointer(20.0 + 75.0, 240.0, true);
    assert!((num(ui.get("feed")) - 0.25).abs() < 1e-9);
    ui.pointer(20.0 + 240.0, 300.0, true); // dragged below the slider
    assert!((num(ui.get("feed")) - 0.8).abs() < 1e-9);
    ui.pointer(500.0, 300.0, true); // past the end
    assert_eq!(num(ui.get("feed")), 1.0);
    ui.pointer(500.0, 300.0, false);
    ui.pointer(100.0, 300.0, false); // moving without the button does nothing
    assert_eq!(num(ui.get("feed")), 1.0);
}

#[test]
fn control_states_snapshots() {
    let mut ui = load();
    ui.frame(1000.0);
    assert_snapshot("controls_rest", &draw(&ui), ARCH);
    // hover the primary button, turn the pump on, press the slider at 80 %
    click(&mut ui, 30.0, 92.0);
    ui.pointer(76.0, 40.0, false);
    ui.frame(2000.0);
    assert_snapshot("controls_hover_toggled", &draw(&ui), ARCH);
    ui.pointer(260.0, 240.0, true);
    ui.frame(3000.0);
    assert_snapshot("controls_slider_pressed", &draw(&ui), ARCH);
    // the toggle knob springs: half way at 60 ms is between both ends
    ui.pointer(260.0, 240.0, false);
    click(&mut ui, 30.0, 92.0);
    ui.frame(3060.0);
    assert_snapshot("controls_toggle_t060", &draw(&ui), ARCH);
}

fn keys(ui: &mut Ui, ks: &[&str]) {
    for k in ks {
        ui.key(k);
    }
}

#[test]
fn tab_moves_focus_and_enter_space_click() {
    let mut ui = load();
    keys(&mut ui, &["Tab", "Enter"]); // Start
    assert_eq!(num(ui.get("clicks")), 1.0);
    assert_eq!(ui.take_events(), vec!["start".to_string()]);
    keys(&mut ui, &["Tab", "Tab", "Space"]); // the disabled button is skipped: IconButton, Toggle
    assert_eq!(ui.get("pump"), Some(Value::Bool(true)));
    keys(&mut ui, &["Tab", "Space"]); // Checkbox
    assert_eq!(ui.get("log"), Some(Value::Bool(false)));
    keys(&mut ui, &["Tab", "Tab", "Enter"]); // Imperial
    assert_eq!(num(ui.get("unit")), 1.0);
    keys(&mut ui, &["Shift+Tab", "Space"]); // back to Metric
    assert_eq!(num(ui.get("unit")), 0.0);
    keys(&mut ui, &["Shift+Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab", "Enter"]); // wraps to Slider
    keys(&mut ui, &["Tab", "Enter"]); // and forward to Start
    assert_eq!(num(ui.get("clicks")), 2.0);
    keys(&mut ui, &["x"]); // a key no handler takes changes nothing
    assert_eq!(num(ui.get("clicks")), 2.0);
}

#[test]
fn slider_keys_and_click_focus() {
    let mut ui = load();
    click(&mut ui, 20.0 + 150.0, 240.0); // press focuses the slider and sets 0.5
    keys(&mut ui, &["ArrowRight"]);
    keys(&mut ui, &["ArrowRight"]);
    assert!((num(ui.get("feed")) - 0.6).abs() < 1e-9);
    keys(&mut ui, &["ArrowLeft", "End"]);
    assert_eq!(num(ui.get("feed")), 1.0);
    keys(&mut ui, &["Home", "ArrowLeft"]);
    assert_eq!(num(ui.get("feed")), 0.0);
    click(&mut ui, 390.0, 290.0); // empty space: no focus, keys go nowhere
    keys(&mut ui, &["End", "Enter"]);
    assert_eq!(num(ui.get("feed")), 0.0);
    assert_eq!(num(ui.get("clicks")), 0.0);
    click(&mut ui, 200.0, 40.0); // a disabled button does not take focus either
    keys(&mut ui, &["Space"]);
    assert_eq!(num(ui.get("clicks")), 0.0);
}

#[test]
fn focus_ring_snapshot() {
    let mut ui = load();
    keys(&mut ui, &["Tab", "Tab", "Tab"]); // Toggle
    ui.frame(1000.0);
    assert_snapshot("controls_focus_toggle", &draw(&ui), ARCH);
    keys(&mut ui, &["Tab", "Tab", "Tab", "Tab"]); // Slider
    ui.frame(2000.0);
    assert_snapshot("controls_focus_slider", &draw(&ui), ARCH);
}
