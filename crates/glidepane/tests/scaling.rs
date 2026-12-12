//! phase-4/01h: drawing a screen at a scale and `size: fill` screens that take
//! the display size (examples/guide/fill.gp).

use glidepane::demo;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;

fn load(name: &str) -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide").join(name);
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

/// The share of pixels of `small` that differ by more than 40 in a channel
/// from the 2 x 2 average of `big`.
fn halved_differs(big: &Pixmap, small: &Pixmap) -> f64 {
    let mut bad = 0;
    for y in 0..small.height {
        for x in 0..small.width {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = big.pixel(2 * x + dx, 2 * y + dy);
                for c in 0..4 {
                    sum[c] += p[c] as u32;
                }
            }
            let p = small.pixel(x, y);
            if (0..4).any(|c| (sum[c] as i32 / 4 - p[c] as i32).abs() > 40) {
                bad += 1;
            }
        }
    }
    bad as f64 / (small.width * small.height) as f64
}

#[test]
fn scale_two_doubles_the_pixels_and_draws_the_same_picture() {
    let mut ui = load("kit-hmi.gp");
    let one = draw(&ui);
    assert!(ui.set_scale(2.0));
    ui.frame(0.0);
    assert_eq!((ui.scene().width, ui.scene().height), (1600, 960));
    assert_eq!(ui.size(), (800.0, 480.0));
    let two = draw(&ui);
    let share = halved_differs(&two, &one);
    // text edges are placed on a finer pixel grid at scale 2
    assert!(share < 0.01, "{:.2} % of pixels differ", share * 100.0);
    assert!(!ui.set_scale(100.0) && !ui.set_scale(0.0) && !ui.set_scale(f64::NAN));
    assert_eq!(ui.scale(), 2.0);
}

#[test]
fn input_stays_in_screen_units_at_a_scale() {
    let mut ui = load("kit-keyboard.gp");
    assert!(ui.set_scale(1.5));
    ui.frame(0.0);
    // the same tap as at scale 1 (tests/keyboard.rs finds keys the same way)
    let d = ui.dump();
    let pos = d.find("\"text\":\"q\"").expect("key q");
    let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
    let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
    let (x, y) = (v[0] + v[2] / 2.0, v[1] + v[3] / 2.0);
    for (px, py) in [(120.0, 56.0), (x, y)] {
        // the Operator field, then the key
        ui.pointer(px, py, true);
        ui.pointer(px, py, false);
        ui.frame(0.0);
    }
    assert_eq!(ui.get("name").map(|v| v.text()), Some("Işıkq".into()));
}

#[test]
fn fill_takes_the_display_and_keeps_values() {
    let mut ui = load("fill.gp");
    assert!(ui.fills());
    assert_eq!(ui.size(), (800.0, 480.0));
    assert!(ui.lint().is_empty(), "{:?}", ui.lint());
    assert!(ui.set("temp", Value::Num(30.0)));
    ui.set_display(1280.0, 800.0).unwrap();
    ui.frame(0.0);
    assert_eq!(ui.size(), (1280.0, 800.0));
    assert_eq!((ui.scene().width, ui.scene().height), (1280, 800));
    assert!(ui.lint().is_empty(), "{:?}", ui.lint());
    assert_eq!(ui.get("temp").map(|v| v.text()), Some("30".into()));
    // a fixed-size screen ignores the display
    let mut fixed = load("kit-hmi.gp");
    assert!(!fixed.fills());
    fixed.set_display(1280.0, 800.0).unwrap();
    assert_eq!(fixed.size(), (800.0, 480.0));
}
