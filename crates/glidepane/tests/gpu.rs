//! GPU renderer against the CPU snapshots (CROSS_RENDERER tolerance).
//! Needs `--features gpu` and a GPU adapter (Mesa llvmpipe/lavapipe is fine);
//! run by .github/workflows/render.yml.
#![cfg(feature = "gpu")]

mod common;

use glidepane::core::anim::Animator;
use glidepane::core::reactive::Store;
use glidepane::demo;
use glidepane::render::gpu::{GpuRenderer, wgpu};
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{Fonts, Pixmap, Renderer};

fn gpu() -> GpuRenderer {
    GpuRenderer::headless(Fonts::inter().expect("fonts"), wgpu::Backends::VULKAN | wgpu::Backends::GL)
        .expect("GPU adapter")
}

fn draw(scene: &glidepane::core::scene::Scene) -> Pixmap {
    let mut pm = Pixmap::new(scene.width, scene.height);
    gpu().render(scene, &mut pm, &[scene.full_rect()]);
    pm
}

#[test]
fn gpu_reference_dashboard_matches_cpu_snapshot() {
    let mut st = Store::new();
    let sim = demo::Sim::default();
    let (mut scene, sig) = demo::reference_dashboard(&mut st, &sim, &demo::shared_fonts().unwrap());
    let mut last = sim.rpm();
    sig.apply(&mut st, &mut Animator::new(), &sim, &mut last, 0.0);
    scene.update(&st);
    assert_snapshot("reference_dashboard", &draw(&scene), Tolerance::CROSS_RENDERER);
}

#[test]
fn gpu_static_scene_matches_cpu_snapshot() {
    assert_snapshot("scene_static", &draw(&demo::kitchen_sink()), Tolerance::CROSS_RENDERER);
}

/// phase-1/06a: examples/ui/motion.gp at fixed times, against the CPU snapshots.
#[test]
fn gpu_motion_primitives_match_cpu_snapshots() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/motion.gp");
    for t in [0.0, 100.0, 250.0, 1000.0] {
        let mut ui = glidepane::ui::Ui::load(&path, None, demo::shared_fonts().unwrap()).expect("motion.gp");
        ui.frame(0.0);
        ui.set("on", true);
        ui.frame(0.0);
        if t > 0.0 {
            ui.frame(t);
        }
        assert_snapshot(&format!("motion_t{:04}", t as u32), &draw(ui.scene()), Tolerance::CROSS_RENDERER);
    }
}

/// phase-1/06b: keyframes, sequence, stagger and shadow/blur on the GPU.
#[test]
fn gpu_motion_core_and_effects_match_cpu_snapshots() {
    for t in [0u32, 150, 300] {
        assert_snapshot(
            &format!("motion_core_t{t:03}"),
            &draw(&common::motion_core(t as f64)),
            Tolerance::CROSS_RENDERER,
        );
    }
    assert_snapshot("effects", &draw(common::effects().scene()), Tolerance::CROSS_RENDERER);
}

/// phase-1/06c: page transitions on the GPU.
#[test]
fn gpu_page_transitions_match_cpu_snapshots() {
    use glidepane::ui::Transition;
    for t in [0u32, 100, 200] {
        let ui = common::pages_at(Transition::Slide(200.0), t as f64);
        assert_snapshot(&format!("pages_slide_t{t:03}"), &draw(ui.scene()), Tolerance::CROSS_RENDERER);
    }
    let ui = common::pages_at(Transition::Fade(200.0), 100.0);
    assert_snapshot("pages_fade_t100", &draw(ui.scene()), Tolerance::CROSS_RENDERER);
}

/// phase-1/08: the dashboard written in the UI language, on the GPU.
#[test]
fn gpu_gp_dashboard_matches_cpu_snapshot() {
    let sim = demo::Sim::default();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/dashboard.gp");
    let mut ui = glidepane::ui::Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>()));
    ui.set("rpm", sim.rpm());
    ui.set("samples", sim.samples.clone());
    let t = sim.tick as f32 * 0.033;
    ui.set("temperature", format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()));
    ui.set("pressure", format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()));
    ui.set("output", format!("1 {}", 284 + sim.tick / 30));
    ui.frame(0.0);
    assert_snapshot("gp_dashboard", &draw(ui.scene()), Tolerance::CROSS_RENDERER);
}
