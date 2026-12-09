//! phase-1/07: the ten reference animations of bench/animations/glidepane.gp,
//! driven like the harness (step + 1 every 1500 ms, 60 Hz frames). Each one
//! must change the picture after the first step and match its snapshot
//! 250 ms into the first step.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot, compare};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };
const SCREENS: [&str; 10] = ["Gauge", "List", "Page", "Card", "Spring", "Cascade", "Ring", "Toast", "Chart", "Theme"];

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

/// Runs `ui` from `from` to `to` ms in 60 Hz frames, setting `step` like the harness.
fn run(ui: &mut Ui, from: f64, to: f64) {
    let mut t = from;
    while t < to {
        t = (t + 1000.0 / 60.0).min(to);
        ui.set("step", (t / 1500.0).floor() as i64);
        ui.frame(t);
    }
}

#[test]
fn ten_reference_animations() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bench/animations/glidepane.gp");
    for name in SCREENS {
        let mut ui = Ui::load(&path, Some(name), demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{name}: {}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        assert_eq!(ui.current_screen(), name);
        ui.frame(0.0);
        run(&mut ui, 0.0, 1400.0);
        let before = draw(&ui);
        run(&mut ui, 1400.0, 1750.0);
        let after = draw(&ui);
        let (diff, _) = compare(&before, &after).unwrap();
        assert!(diff.differing_pixels > 100, "{name}: nothing moved after step 1");
        assert_snapshot(&format!("refanim_{}", name.to_lowercase()), &after, ARCH);
    }
}
