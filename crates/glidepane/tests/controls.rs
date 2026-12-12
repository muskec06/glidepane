//! phase-2/02a: the input components of crates/glidepane/kit/input.gp driven by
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
    click(&mut ui, 288.0, 40.0); // the icon button
    assert_eq!(ui.take_events(), vec!["close".to_string()]);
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

fn fields() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/controls.gp");
    let mut ui = Ui::load(&path, Some("Fields"), demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui
}

fn text(ui: &Ui, name: &str) -> String {
    ui.get(name).map(|v| v.text()).unwrap_or_default()
}

#[test]
fn text_field_typing_editing_submit() {
    let mut ui = fields();
    keys(&mut ui, &["Tab", "A", "d", "a", "Space", "L", "x", "Backspace"]);
    assert_eq!(text(&ui, "name"), "Ada L");
    keys(&mut ui, &["Home", "Shift+ArrowRight", "Shift+ArrowRight", "Ctrl+x", "End", "Ctrl+v", "Enter"]);
    assert_eq!(text(&ui, "name"), "a LAd");
    assert_eq!(text(&ui, "sent"), "a LAd");
    keys(&mut ui, &["Tab", "Ctrl+a", "Delete"]); // next field: select all, delete
    assert_eq!(text(&ui, "batch"), "");
    keys(&mut ui, &["Tab", "x"]); // the disabled field is skipped: Tab wraps to the first
    assert_eq!(text(&ui, "name"), "a LAdx");
    assert_eq!(text(&ui, "batch"), "");
    assert!(ui.take_events().is_empty());
}

#[test]
fn text_field_pointer_places_caret_and_selects() {
    let mut ui = fields();
    // click the batch field near its end, type
    click(&mut ui, 300.0, 147.0);
    keys(&mut ui, &["7"]);
    assert_eq!(text(&ui, "batch"), "B-10427");
    // drag from the start over the first two characters, replace them
    let two = demo::shared_fonts().unwrap().borrow_mut().advance("B-", 14.0, 400.0) as f64;
    ui.pointer(33.0, 147.0, true);
    ui.pointer(32.0 + two + 1.0, 147.0, true);
    ui.pointer(32.0 + two + 1.0, 147.0, false);
    keys(&mut ui, &["Z"]);
    assert_eq!(text(&ui, "batch"), "Z10427");
    click(&mut ui, 100.0, 237.0); // disabled: no focus, typing goes nowhere
    keys(&mut ui, &["q"]);
    assert_eq!(text(&ui, "batch"), "Z10427");
}

#[test]
fn text_field_snapshots() {
    let mut ui = fields();
    ui.frame(1000.0);
    assert_snapshot("fields_rest", &draw(&ui), ARCH);
    keys(&mut ui, &["Tab", "H", "i", "Tab", "Ctrl+a", "Backspace"]);
    ui.frame(2000.0);
    ui.frame(2300.0); // the error text has faded in
    assert_snapshot("fields_typed_error", &draw(&ui), ARCH);
    keys(&mut ui, &["Shift+Tab", "Shift+Home"]);
    ui.frame(3000.0);
    assert_snapshot("fields_selected", &draw(&ui), ARCH);
}
