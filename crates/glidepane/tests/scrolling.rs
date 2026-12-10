//! phase-2/03c: `scroll` (wheel, drag, momentum, clipping of input) and the
//! page stack transitions, headless.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Transition, Ui};
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/scrolling.gp");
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

/// Centre of list row `i` with the list scrolled by `off`.
fn row(i: f64, off: f64) -> (f64, f64) {
    (100.0, 76.0 + i * 56.0 + 26.0 - off)
}

#[test]
fn click_picks_and_wheel_scrolls_with_clamping() {
    let mut ui = load();
    let (x, y) = row(2.0, 0.0);
    click(&mut ui, x, y);
    assert_eq!(num(&ui, "picked"), 2.0);
    assert_eq!(ui.take_events(), vec!["open".to_string()]);
    let (_, max) = ui.scroll_offset(0).unwrap();
    assert_eq!(max, 20.0 * 56.0 + 44.0 - 380.0, "20 rows of 52 + gap 4, the slider");
    ui.wheel(100.0, 200.0, 0.0, 300.0);
    assert_eq!(num(&ui, "off"), 300.0, "on change gets the offset");
    ui.frame(1016.0);
    assert_snapshot("scroll_wheel_300", &draw(&ui), ARCH);
    let (x, y) = row(7.0, 300.0);
    click(&mut ui, x, y);
    assert_eq!(num(&ui, "picked"), 7.0, "rows move with the offset");
    click(&mut ui, 100.0, 70.0); // row 6 is there, above the scroll's box: clipped
    assert_eq!(num(&ui, "picked"), 7.0);
    ui.wheel(100.0, 200.0, 0.0, 10_000.0);
    assert_eq!(ui.scroll_offset(0).unwrap().0, max);
    ui.wheel(100.0, 200.0, 0.0, -10_000.0);
    assert_eq!(ui.scroll_offset(0).unwrap().0, 0.0);
    ui.wheel(500.0, 130.0, 0.0, 100.0); // the horizontal one takes the wheel too
    assert_eq!(ui.scroll_offset(1).unwrap().0, 100.0);
    assert_eq!(ui.scroll_offset(0).unwrap().0, 0.0);
}

#[test]
fn drag_scrolls_without_clicking_then_coasts() {
    let mut ui = load();
    let mut t = 1000.0;
    ui.pointer(100.0, 400.0, true);
    for k in 1..=10 {
        t += 16.0;
        ui.frame(t);
        ui.pointer(100.0, 400.0 - 20.0 * k as f64, true);
    }
    let dragged = ui.scroll_offset(0).unwrap().0;
    assert_eq!(dragged, 200.0, "follows the pointer once past the 6 px slop");
    ui.pointer(100.0, 200.0, false);
    assert_eq!(num(&ui, "picked"), -1.0, "a drag is not a click");
    t += 16.0;
    ui.frame(t);
    let coasting = ui.scroll_offset(0).unwrap().0;
    assert!(coasting > dragged, "keeps moving after release: {coasting}");
    ui.frame(t + 2000.0);
    let rest = ui.scroll_offset(0).unwrap().0;
    assert!(rest > coasting && rest < dragged + 1000.0, "slows down and stops: {rest}");
    ui.frame(t + 3000.0); // the thumb fades 700 ms after the last move, in 300 ms
    assert!(ui.frame(t + 3100.0).is_empty(), "still, and the thumb has faded");
}

#[test]
fn slider_inside_a_scroll_keeps_its_drag() {
    let mut ui = load();
    ui.wheel(100.0, 200.0, 0.0, 10_000.0);
    ui.frame(1000.0); // boxes move with the frame
    let off = ui.scroll_offset(0).unwrap().0;
    // the slider is the last child: its track at 20 * 56 + 28 in the column
    let y = 76.0 + 20.0 * 56.0 + 30.0 - off;
    ui.pointer(20.0 + 160.0, y, true);
    ui.frame(1016.0);
    ui.pointer(20.0 + 160.0, y - 40.0, true);
    ui.pointer(20.0 + 240.0, y - 40.0, true);
    ui.pointer(20.0 + 240.0, y - 40.0, false);
    assert_eq!(ui.scroll_offset(0).unwrap().0, off, "no scrolling");
    assert!((num(&ui, "feed") - 0.8).abs() < 1e-9, "{}", num(&ui, "feed"));
}

#[test]
fn page_stack_push_and_pop() {
    let mut ui = load();
    let (x, y) = row(1.0, 0.0);
    click(&mut ui, x, y);
    assert_eq!(ui.take_events(), vec!["open".to_string()]);
    assert!(ui.show("Line", Transition::Push(300.0)));
    ui.frame(1000.0);
    ui.frame(1150.0);
    assert_snapshot("pages_push_t150", &draw(&ui), ARCH);
    ui.frame(1400.0);
    click(&mut ui, 28.0, 28.0); // back
    assert_eq!(ui.take_events(), vec!["back".to_string()]);
    assert!(ui.show("Lines", Transition::Pop(300.0)));
    ui.frame(1400.0);
    ui.frame(1550.0);
    assert_snapshot("pages_pop_t150", &draw(&ui), ARCH);
    ui.frame(2000.0);
    assert_eq!(ui.current_screen(), "Lines");
    assert_snapshot("pages_back", &draw(&ui), ARCH);
}
