//! phase-4/01f: TrendChart and Table of crates/glidepane/kit/display.gp
//! (examples/guide/kit-data.gp): pixels of the trend, app updates, row
//! selection and scrolling, and snapshots in the three themes.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/kit-data.gp");
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(2000.0);
    ui
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

/// Pixels in `x0..x1, y0..y1` within `tol` of `rgb`.
fn count(pm: &Pixmap, (x0, y0, x1, y1): (u32, u32, u32, u32), rgb: [u8; 3], tol: i32) -> usize {
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = pm.pixel(x, y);
            (0..3).all(|i| (p[i] as i32 - rgb[i] as i32).abs() <= tol)
        })
        .count()
}

const PLOT: (u32, u32, u32, u32) = (76, 64, 760, 190);
const ACCENT: [u8; 3] = [0x2f, 0xd6, 0xa3];
const WARN: [u8; 3] = [0xff, 0xb5, 0x47];

fn floats(v: &[f64]) -> Value {
    v.to_vec().into()
}

#[test]
fn trend_draws_series_limits_and_follows_the_app() {
    let mut ui = load();
    let pm = draw(&ui);
    assert!(count(&pm, PLOT, ACCENT, 30) > 600, "the first series");
    assert!(count(&pm, PLOT, WARN, 30) > 600, "the second series");
    // limit 76 on 55..80 over 126 px: y = 64 + 126 - 21/25 * 126 = 84.2
    // $danger at 80 % over $panel
    assert!(count(&pm, (100, 82, 700, 87), [208, 79, 81], 12) > 1000, "the limit line");
    // min/max: a series at 55 lies on the bottom edge, one at 80 on the top
    ui.set("temp", floats(&[55.0; 12]));
    ui.set("limit", floats(&[80.0; 12]));
    ui.frame(2100.0);
    let pm = draw(&ui);
    assert!(count(&pm, (100, 186, 700, 191), ACCENT, 40) > 500, "55 at the bottom");
    assert!(count(&pm, (100, 63, 700, 67), WARN, 40) > 500, "80 at the top");
    // values that are not numbers are left out, not drawn as NaN
    ui.set("temp", floats(&[60.0, f64::NAN, f64::INFINITY, 70.0]));
    ui.frame(2200.0);
    draw(&ui);
}

fn row_texts(ui: &Ui) -> usize {
    ui.dump().matches("\"text\":\"B-10").count()
}

#[test]
fn table_selects_scrolls_and_follows_the_app() {
    let mut ui = load();
    assert_eq!(ui.get("row").map(|v| v.num()), Some(2.0));
    ui.pointer(300.0, 417.0, true);
    ui.pointer(300.0, 417.0, false);
    assert_eq!(ui.get("row").map(|v| v.num()), Some(3.0), "the fourth row (B-1024)");
    ui.frame(2300.0);
    assert_snapshot("data_dark_row3", &draw(&ui), ARCH);
    // the rows scroll: after scrolling to the end the last row is under the pointer
    ui.wheel(300.0, 400.0, 0.0, 400.0);
    ui.frame(2400.0);
    ui.pointer(300.0, 445.0, true);
    ui.pointer(300.0, 445.0, false);
    assert_eq!(ui.get("row").map(|v| v.num()), Some(5.0), "B-1026 after scrolling");
    // fewer rows from the app: only those are shown
    let two: Vec<Value> = ["B-1030", "B-1031"]
        .iter()
        .map(|b| Value::from(vec![Value::from(*b), "Mix".into(), "1".into(), "OK".into()]))
        .collect();
    ui.set("batches", Value::from(two));
    ui.frame(2500.0);
    assert_eq!(row_texts(&ui), 2);
}

#[test]
fn data_in_light_and_contrast() {
    let mut ui = load();
    for t in ["light", "contrast"] {
        assert!(ui.set_theme(t, 0.0));
        ui.frame(3000.0);
        assert!(ui.lint().is_empty(), "{t}: {:?}", ui.lint());
        assert_snapshot(&format!("data_{t}"), &draw(&ui), ARCH);
    }
}
