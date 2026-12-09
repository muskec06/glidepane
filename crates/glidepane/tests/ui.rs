//! phase-1/04a: a `.gp` screen at run time: bindings, layout, pointer input.

use glidepane::core::reactive::Store;
use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot, compare};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Writes `src` to a fresh folder and loads it.
fn load(name: &str, src: &str) -> Ui {
    let dir = std::env::temp_dir().join(format!("gp-ui-test-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.gp"));
    std::fs::write(&path, src).unwrap();
    match Ui::load(&path, None, demo::shared_fonts().unwrap()) {
        Ok(ui) => ui,
        Err(e) => panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")),
    }
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

const COUNTER: &str = r#"
screen Counter {
  size: 200, 100; fill: #000000
  in label: string = "a"
  out clicks: int = 0
  event go
  text label { at: 10, 10; color: #ffffff; font: 14 }
  rect { at: 100, 50; size: 80, 40; fill: pressed ? #ff0000 : #00ff00; on click: { clicks = clicks + 1; emit go } }
  text "{clicks}" { at: 10, 60; color: #ffffff; font: 14 }
}
"#;

#[test]
fn binding_update_dirties_only_its_element() {
    let mut ui = load("counter", COUNTER);
    ui.frame(0.0);
    assert!(ui.frame(16.0).is_empty(), "nothing changed, nothing to draw");
    assert!(ui.set("label", "bbbb"));
    let damage = ui.frame(32.0);
    let area: u64 = damage.iter().map(|d| d.area()).sum();
    assert!(!damage.is_empty() && area < 200 * 30, "damage {damage:?}");
    assert!(damage.iter().all(|d| d.y < 40), "only the label row: {damage:?}");
    assert!(!ui.set("nope", 1.0));
}

#[test]
fn headless_click_runs_handler_and_emits() {
    let mut ui = load("click", COUNTER);
    ui.frame(0.0);
    let seen = Rc::new(Cell::new(0));
    let s = seen.clone();
    ui.on("go", move |ui| {
        s.set(s.get() + 1);
        ui.set("label", "clicked");
    });
    // Press outside, release inside: no click.
    ui.pointer(5.0, 5.0, true);
    ui.pointer(120.0, 60.0, true);
    ui.pointer(120.0, 60.0, false);
    assert_eq!(ui.get("clicks"), Some(Value::Num(0.0)));
    // Press shows `pressed`, release on the same element clicks.
    ui.pointer(120.0, 60.0, true);
    ui.frame(16.0);
    assert_eq!(draw(&ui).pixel(140, 70), [255, 0, 0, 255]);
    ui.pointer(121.0, 61.0, false);
    ui.frame(32.0);
    assert_eq!(draw(&ui).pixel(140, 70), [0, 255, 0, 255]);
    assert_eq!(ui.get("clicks"), Some(Value::Num(1.0)));
    assert_eq!(ui.take_events(), vec!["go".to_string()]);
    assert_eq!(seen.get(), 1);
    assert_eq!(ui.get("label"), Some(Value::Str("clicked".into())));
}

const PROPS: &str = r#"
component Bar(value: float) rect {
  fill: #333333
  prop shown: float = value
  animate shown: 100ms linear
  rect { size: shown * 100, 10; fill: #ffffff }
}
screen Props {
  size: 120, 40
  in v: float = 0
  column { at: 10, 10; gap: 4
    repeat i in 2 { Bar { size: 100, 10; value: v * (i + 1) / 2 } }
  }
}
"#;

#[test]
fn prop_animates_and_repeat_expands() {
    let mut ui = load("props", PROPS);
    ui.frame(0.0);
    assert_eq!(ui.counts(), (6, 4), "screen, column, 2 x (Bar, bar fill)");
    ui.set("v", 1.0);
    ui.frame(10.0);
    ui.frame(60.0);
    // Half way: the second bar is 50 px wide, the first 25 px.
    let pm = draw(&ui);
    assert_eq!(pm.pixel(10 + 48, 10 + 14 + 5), [255, 255, 255, 255]);
    assert_eq!(pm.pixel(10 + 52, 10 + 14 + 5), [51, 51, 51, 255]);
    assert_eq!(pm.pixel(10 + 23, 15), [255, 255, 255, 255]);
    assert_eq!(pm.pixel(10 + 27, 15), [51, 51, 51, 255]);
    ui.frame(200.0);
    assert_eq!(draw(&ui).pixel(10 + 98, 10 + 14 + 5), [255, 255, 255, 255]);
}

/// The reference dashboard written in `.gp`: a snapshot of its own, and equal
/// to the Rust-built one within `CROSS_RENDERER`.
#[test]
fn gp_dashboard_renders() {
    let sim = demo::Sim::default();
    let mut ui = Ui::load(&root().join("examples/ui/dashboard.gp"), None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>()));
    ui.set("rpm", sim.rpm());
    ui.set("samples", sim.samples.clone());
    let t = sim.tick as f32 * 0.033;
    ui.set("temperature", format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()));
    ui.set("pressure", format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()));
    ui.set("output", format!("1 {}", 284 + sim.tick / 30));
    ui.frame(0.0);
    let pm = draw(&ui);
    assert_snapshot("gp_dashboard", &pm, ARCH);

    let mut st = Store::new();
    let (mut scene, sig) = demo::reference_dashboard(&mut st, &sim, &demo::shared_fonts().unwrap());
    let mut an = glidepane::core::anim::Animator::new();
    let mut last = sim.rpm();
    sig.apply(&mut st, &mut an, &sim, &mut last, 0.0);
    scene.update(&st);
    let mut rust = Pixmap::new(800, 480);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(&scene, &mut rust, &[scene.full_rect()]);
    let (d, _) = compare(&pm, &rust).expect("same size");
    eprintln!("gp vs rust dashboard: {:.4} of pixels differ (noise > 2: {:.4})", d.differing_share(), d.share_above(2));
    // phase-1/05: the .gp screen equals the Rust-built one within the
    // tolerance used between renderers.
    assert!(d.within(Tolerance::CROSS_RENDERER), "gp vs rust: {d:?}");
    assert_snapshot("reference_dashboard", &pm, Tolerance::CROSS_RENDERER);
}
