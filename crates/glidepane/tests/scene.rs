//! Snapshot tests of the retained scene on the CPU renderer.

use glidepane::core::anim::{Animator, Easing, Spring};
use glidepane::core::reactive::Store;
use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot, compare};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};

/// SIMD paths differ slightly between x86_64 and arm64.
const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn renderer() -> CpuRenderer {
    CpuRenderer::new(Fonts::inter().expect("fonts"), 0)
}

fn full(scene: &glidepane::core::scene::Scene, r: &mut CpuRenderer) -> Pixmap {
    let mut pm = Pixmap::new(scene.width, scene.height);
    r.render(scene, &mut pm, &[scene.full_rect()]);
    pm
}

#[test]
fn static_scene() {
    let scene = demo::kitchen_sink();
    assert_snapshot("scene_static", &full(&scene, &mut renderer()), ARCH);
}

#[test]
fn animation_frames() {
    let mut st = Store::new();
    let (mut scene, bar, dot) = demo::motion(&mut st);
    let mut an = Animator::new();
    an.tween(&st, bar, 1.0, 1000.0, Easing::EaseInOut, 0.0);
    an.spring_to(&st, dot, 200.0, Spring::BOUNCY, 0.0); // ~30% overshoot stays in frame
    let mut r = renderer();
    let mut t: f64 = 0.0;
    for at in [0.0, 250.0, 500.0, 1000.0] {
        while t < at {
            t = (t + 16.0).min(at); // 60 Hz frames, exact end time
            an.tick(&mut st, t);
        }
        an.tick(&mut st, t);
        scene.update(&st);
        assert_snapshot(&format!("anim_t{:04}", at as u32), &full(&scene, &mut r), ARCH);
    }
}

/// Redrawing only the damage gives the same pixels as a full redraw.
#[test]
fn dirty_regions_match_full_redraw() {
    let mut st = Store::new();
    let (mut scene, value) = demo::dashboard(&mut st);
    let mut r = renderer();
    scene.update(&st);
    let mut pm = Pixmap::new(scene.width, scene.height);
    let first = scene.take_damage(4);
    r.render(&scene, &mut pm, &first);
    for v in [0.1, 0.75, 0.95, 0.3] {
        st.set(value, v);
        scene.update(&st);
        let damage = scene.take_damage(4);
        let share: u64 = damage.iter().map(|d| d.area()).sum();
        assert!(share < 800 * 480 / 2, "gauge damage stays local: {damage:?}");
        r.render(&scene, &mut pm, &damage);
        let (d, _) = compare(&pm, &full(&scene, &mut renderer())).unwrap();
        assert!(
            d.max_channel <= 2,
            "value {v}: dirty redraw differs: max {} on {} px",
            d.max_channel,
            d.differing_pixels
        );
    }
    assert_snapshot("dashboard_gauge", &pm, ARCH);
}

/// The full reference screen (bench/ has the same in Slint and Flutter).
#[test]
fn reference_dashboard() {
    let mut st = Store::new();
    let sim = demo::Sim::default();
    let (mut scene, sig) = demo::reference_dashboard(&mut st, &sim, &demo::shared_fonts().unwrap());
    let mut an = Animator::new();
    let mut last = sim.rpm();
    sig.apply(&mut st, &mut an, &sim, &mut last, 0.0);
    scene.update(&st);
    assert_snapshot("reference_dashboard", &full(&scene, &mut renderer()), ARCH);
}
