//! phase-2/03b: the overlay components of crates/glidepane/kit/overlay.gp
//! (headless): `layer: overlay`, `on outside`, snapshots and motion.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/overlays.gp");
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

fn text(ui: &Ui, name: &str) -> String {
    ui.get(name).map(|v| v.text()).unwrap_or_default()
}

fn truthy(ui: &Ui, name: &str) -> bool {
    ui.get(name).is_some_and(|v| v.truthy())
}

/// Row `i` of the open dropdown menu (menu at 20, 64; rows 36 high from 4).
fn option(i: f64) -> (f64, f64) {
    (120.0, 20.0 + 44.0 + 4.0 + i * 36.0 + 18.0)
}

#[test]
fn dropdown_opens_over_its_clip_and_closes_outside() {
    let mut ui = load();
    click(&mut ui, 100.0, 40.0);
    ui.frame(1000.0);
    ui.frame(1200.0);
    assert_snapshot("overlays_dropdown_open", &draw(&ui), ARCH);
    let (x, y) = option(1.0);
    click(&mut ui, x, y);
    assert_eq!(text(&ui, "recipe"), "Recipe B");
    // closed: the place of the menu takes no clicks
    let (x, y) = option(2.0);
    click(&mut ui, x, y);
    assert_eq!(text(&ui, "recipe"), "Recipe B");
    click(&mut ui, 100.0, 40.0); // open again
    click(&mut ui, 600.0, 300.0); // elsewhere: closes
    let (x, y) = option(0.0);
    click(&mut ui, x, y);
    assert_eq!(text(&ui, "recipe"), "Recipe B", "the menu closed on the outside click");
    // keys: the dropdown is the first focusable element
    ui.key("Tab");
    ui.key("ArrowDown");
    assert_eq!(text(&ui, "recipe"), "Recipe C");
    ui.key("ArrowDown");
    ui.key("ArrowUp");
    ui.key("ArrowUp");
    assert_eq!(text(&ui, "recipe"), "Recipe A");
    ui.key("Escape");
    assert_eq!(text(&ui, "recipe"), "Recipe A");
}

#[test]
fn dialog_is_modal_and_confirms() {
    let mut ui = load();
    click(&mut ui, 76.0, 420.0);
    assert!(truthy(&ui, "ask"));
    ui.frame(1000.0);
    ui.frame(1075.0);
    assert_snapshot("overlays_dialog_t075", &draw(&ui), ARCH);
    ui.frame(1400.0);
    assert_snapshot("overlays_dialog", &draw(&ui), ARCH);
    click(&mut ui, 76.0, 420.0); // under the scrim
    click(&mut ui, 100.0, 40.0); // the dropdown under the scrim
    ui.frame(1500.0);
    assert!(truthy(&ui, "ask") && !truthy(&ui, "stopped"));
    click(&mut ui, 200.0 + 152.0 + 56.0, 300.0); // Cancel
    assert!(!truthy(&ui, "ask") && !truthy(&ui, "stopped"));
    click(&mut ui, 76.0, 420.0);
    click(&mut ui, 200.0 + 272.0 + 56.0, 300.0); // Stop
    assert!(!truthy(&ui, "ask") && truthy(&ui, "stopped"));
}

#[test]
fn tooltip_waits_500ms() {
    let mut ui = load();
    ui.pointer(320.0, 100.0, false);
    ui.frame(1000.0);
    ui.frame(1400.0);
    let before = draw(&ui);
    ui.frame(1650.0);
    let after = draw(&ui);
    assert_ne!(before.data, after.data, "the tooltip shows after 500 ms");
    assert_snapshot("overlays_tooltip", &after, ARCH);
    ui.pointer(600.0, 300.0, false);
    ui.frame(1650.0);
    ui.frame(1800.0);
    assert_eq!(draw(&ui).data, draw(&load()).data, "gone again");
}

#[test]
fn toast_slides_in_and_dismisses() {
    let mut ui = load();
    ui.set("msg", "Batch 1042 finished with 2 warnings");
    ui.frame(1000.0);
    ui.frame(1125.0);
    assert_snapshot("overlays_toast_t125", &draw(&ui), ARCH);
    ui.frame(1500.0);
    click(&mut ui, 220.0 + 312.0 + 20.0, 480.0 - 72.0 + 24.0); // its close button
    assert_eq!(ui.take_events(), vec!["dismissed".to_string()]);
}
