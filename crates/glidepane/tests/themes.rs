//! phase-2/04: one kit, three themes (crates/glidepane/kit/theme.gp), switched at run
//! time. Snapshots of the gallery screen in each theme; a switch moves the
//! colours in the given time and other tokens at once.

use glidepane::core::Color;
use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load(file: &str) -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui").join(file);
    Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")))
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

fn px(pm: &Pixmap, x: u32, y: u32) -> Color {
    let p = pm.pixel(x, y);
    Color::rgba(p[0], p[1], p[2], p[3])
}

#[test]
fn gallery_in_each_theme() {
    let mut ui = load("gallery.gp");
    assert_eq!(ui.themes(), ["dark", "light", "contrast"]);
    assert_eq!(ui.theme(), Some("dark"));
    for name in ["dark", "light", "contrast"] {
        assert!(ui.set_theme(name, 0.0));
        ui.frame(0.0);
        ui.frame(2000.0);
        assert_eq!(ui.theme(), Some(name));
        assert_snapshot(&format!("themes_gallery_{name}"), &draw(&ui), ARCH);
    }
}

#[test]
fn switch_moves_colours_in_time() {
    let mut ui = load("gallery.gp");
    ui.frame(0.0);
    ui.frame(1000.0);
    let dark = Color::hex(0x0c0f14);
    let light = Color::hex(0xf4f6f9);
    let bg = |ui: &Ui| px(&draw(ui), 440, 6);
    assert_eq!(bg(&ui), dark);
    assert!(!ui.set_theme("sepia", 300.0));
    assert!(ui.set_theme("light", 300.0));
    // the switch starts with the next frame and is linear
    ui.frame(2000.0);
    assert_eq!(bg(&ui), dark);
    assert_eq!(ui.scene().background, dark);
    ui.frame(2150.0);
    let mid = bg(&ui);
    assert_eq!(mid, dark.mix(light, 0.5));
    ui.frame(2300.0);
    assert_eq!(bg(&ui), light);
    assert_eq!(ui.scene().background, light);
    // back to dark: the text colour of the theme moves too
    assert!(ui.set_theme("dark", 300.0));
    ui.frame(3000.0);
    ui.frame(3150.0);
    let half = draw(&ui);
    assert_eq!(px(&half, 440, 6), mid);
    ui.frame(3300.0);
    assert_eq!(bg(&ui), dark);
}

#[test]
fn shape_type_and_motion_tokens_switch_at_once() {
    let mut ui = load("gallery.gp");
    ui.frame(0.0);
    ui.frame(1000.0);
    let corner = |pm: &Pixmap| px(pm, 21, 77);
    // dark: the primary Button's corner (radius 10) shows the background
    assert_eq!(corner(&draw(&ui)), Color::hex(0x0c0f14));
    assert!(ui.set_theme("contrast", 300.0));
    ui.frame(1016.0);
    // contrast: radius 2 -> the corner is in the (yellow, moving) fill
    let c = corner(&draw(&ui));
    assert_ne!(c, Color::hex(0x0c0f14).mix(Color::hex(0x000000), 16.0 / 300.0));
    ui.frame(1400.0);
    assert_eq!(corner(&draw(&ui)), Color::hex(0xffd400));
    // contrast has no motion: a toggle's track colour changes in one frame
    let before = px(&draw(&ui), 30, 148);
    ui.pointer(30.0, 148.0, true);
    ui.pointer(30.0, 148.0, false);
    assert_eq!(ui.get("pump").map(|v| v.truthy()), Some(false));
    ui.frame(1416.0);
    let after = px(&draw(&ui), 30, 148);
    assert_ne!(before, after);
    assert_eq!(after, Color::hex(0xffffff));
}
