//! The reference dashboard from examples/ui/dashboard.gp, run headless with
//! the same simulation as `dashboard --bench`:
//!
//!   gp_dashboard --bench N   N frames at 60 Hz; prints JSON with the damage
//!                            share of the .gp screen and of the Rust one,
//!                            and the time of `Ui::frame` and of rendering.

use glidepane::core::anim::Animator;
use glidepane::core::reactive::Store;
use glidepane::demo::{Sim, reference_dashboard, shared_fonts};
use glidepane::render::snapshot::compare;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;
use std::time::Instant;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn apply(ui: &mut Ui, sim: &Sim) {
    let t = sim.tick as f32 * 0.033;
    ui.set("rpm", sim.rpm());
    ui.set("samples", sim.samples.clone());
    ui.set("temperature", format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()));
    ui.set("pressure", format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()));
    ui.set("output", format!("1 {}", 284 + sim.tick / 30));
}

/// Average damage share of the Rust reference screen over `frames`, and its last frame.
fn rust_share(frames: usize) -> Result<(f64, Pixmap), String> {
    let mut st = Store::new();
    let mut sim = Sim::default();
    let (mut scene, sig) = reference_dashboard(&mut st, &sim, &shared_fonts()?);
    let mut an = Animator::new();
    let mut last = sim.rpm();
    sig.apply(&mut st, &mut an, &sim, &mut last, 0.0);
    scene.update(&st);
    scene.take_damage(4);
    let (mut share, mut next) = (0.0, Sim::STEP_MS);
    for f in 1..=frames {
        let now = f as f64 * 1000.0 / 60.0;
        while next <= now {
            sim.step();
            sig.apply(&mut st, &mut an, &sim, &mut last, next);
            next += Sim::STEP_MS;
        }
        an.tick(&mut st, now);
        scene.update(&st);
        share += scene.take_damage(4).iter().map(|d| d.area()).sum::<u64>() as f64 / (800.0 * 480.0);
    }
    let mut pm = Pixmap::new(800, 480);
    CpuRenderer::new(Fonts::inter()?, 0).render(&scene, &mut pm, &[scene.full_rect()]);
    Ok((share / frames as f64, pm))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let frames: usize = args
        .iter()
        .position(|a| a == "--bench")
        .and_then(|i| args.get(i + 1))
        .ok_or("usage: gp_dashboard --bench N")?
        .parse()
        .map_err(|e| format!("{e}"))?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/dashboard.gp");
    let t0 = Instant::now();
    let mut ui = Ui::load(&path, None, shared_fonts()?)
        .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
    let mut sim = Sim::default();
    apply(&mut ui, &sim);
    let first = ui.frame(0.0);
    let build_ms = t0.elapsed().as_secs_f64() * 1e3;
    let mut r = CpuRenderer::new(Fonts::inter()?, 0);
    let mut pm = Pixmap::new(ui.scene().width, ui.scene().height);
    r.render(ui.scene(), &mut pm, &first);
    let area = (ui.scene().width * ui.scene().height) as f64;
    let (mut update, mut render, mut share) = (vec![], vec![], 0.0);
    let mut next = Sim::STEP_MS;
    for f in 1..=frames {
        let now = f as f64 * 1000.0 / 60.0;
        let t = Instant::now();
        while next <= now {
            sim.step();
            apply(&mut ui, &sim);
            next += Sim::STEP_MS;
        }
        let damage = ui.frame(now);
        update.push(t.elapsed().as_secs_f64() * 1e3);
        share += damage.iter().map(|d| d.area()).sum::<u64>() as f64 / area;
        let t = Instant::now();
        r.render(ui.scene(), &mut pm, &damage);
        render.push(t.elapsed().as_secs_f64() * 1e3);
    }
    let gp = share / frames as f64;
    let (rust, rust_pm) = rust_share(frames)?;
    // The damage-only frames must add up to the full picture, close to the Rust one.
    let mut full = Pixmap::new(pm.width, pm.height);
    r.render(ui.scene(), &mut full, &[ui.scene().full_rect()]);
    let (stale, _) = compare(&pm, &full).ok_or("size")?;
    let (vs_rust, _) = compare(&full, &rust_pm).ok_or("size")?;
    println!(
        "{{\"frames\":{frames},\"build_and_first_frame_ms\":{build_ms:.2},\"avg_dirty_share_gp\":{gp:.4},\"avg_dirty_share_rust\":{rust:.4},\"difference_points\":{:.4},\"last_frame_damage_vs_full\":{:.4},\"last_frame_vs_rust\":{:.4},\"ui_frame\":{},\"render\":{}}}",
        gp - rust,
        stale.share_above(2),
        vs_rust.share_above(2),
        stats(&mut update),
        stats(&mut render)
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("gp_dashboard: {e}");
        std::process::exit(1);
    }
}
