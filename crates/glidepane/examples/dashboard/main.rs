//! The reference dashboard on Glidepane, with the measurement modes of
//! bench/slint-dash:
//!   dashboard [--gpu]                      window (see window.rs)
//!   dashboard --gp FILE [--gpu]            window with a .gp screen (pointer input)
//!   dashboard --png out.png [--gpu]
//!   dashboard --bench N [--gpu] [--full]   headless, N frames at 60 Hz
//! `--gpu` needs `--features gpu`. Output: one JSON line on stdout.

use glidepane::core::anim::Animator;
use glidepane::core::reactive::Store;
use glidepane::demo::{Sim, reference_dashboard};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use std::time::Instant;

mod window;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn renderer(gpu: bool, readback: bool) -> Result<Box<dyn Renderer>, String> {
    let fonts = Fonts::inter()?;
    if gpu {
        #[cfg(feature = "gpu")]
        {
            use glidepane::render::gpu::{GpuRenderer, wgpu};
            let backends = match std::env::var("WGPU_BACKEND").as_deref() {
                Ok("gl") => wgpu::Backends::GL,
                Ok("vulkan") => wgpu::Backends::VULKAN,
                _ => wgpu::Backends::VULKAN | wgpu::Backends::GL,
            };
            let mut r = GpuRenderer::headless(fonts, backends)?;
            r.set_readback(readback);
            eprintln!("gpu: {}", r.adapter);
            return Ok(Box::new(r));
        }
        #[cfg(not(feature = "gpu"))]
        {
            let _ = readback;
            return Err("built without --features gpu".into());
        }
    }
    Ok(Box::new(CpuRenderer::new(fonts, 0)))
}

/// Writes the simulation into a `.gp` dashboard's `in` values (names the
/// screen does not declare are ignored).
pub fn apply_sim(ui: &mut glidepane::ui::Ui, sim: &Sim) {
    let t = sim.tick as f32 * 0.033;
    ui.set("rpm", sim.rpm());
    ui.set("samples", sim.samples.clone());
    ui.set("temperature", format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()));
    ui.set("pressure", format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()));
    ui.set("output", format!("1 {}", 284 + sim.tick / 30));
}

fn main() {
    if let Err(e) = run() {
        eprintln!("dashboard: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let val = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let gpu = has("--gpu");
    if val("--png").is_none() && val("--bench").is_none() {
        return window::run(gpu, val("--gp").as_deref().map(std::path::Path::new));
    }
    let mut st = Store::new();
    let mut sim = Sim::default();
    let (mut scene, sig) = reference_dashboard(&mut st, &sim, &glidepane::demo::shared_fonts()?);
    let mut an = Animator::new();
    let mut last = sim.rpm();
    sig.apply(&mut st, &mut an, &sim, &mut last, 0.0);
    scene.update(&st);
    let mut r = renderer(gpu, val("--png").is_some())?;
    let mut pm = Pixmap::new(scene.width, scene.height);
    let first = scene.take_damage(4);
    r.render(&scene, &mut pm, &first);
    if let Some(out) = val("--png") {
        std::fs::write(&out, pm.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let frames: usize =
        val("--bench").ok_or("usage: dashboard --png out.png | --bench N")?.parse().map_err(|e| format!("{e}"))?;
    let full = has("--full");
    let (mut times, mut share) = (Vec::with_capacity(frames), 0.0);
    let mut next_step = Sim::STEP_MS;
    for f in 1..=frames {
        let now = f as f64 * 1000.0 / 60.0;
        let t0 = Instant::now();
        while next_step <= now {
            sim.step();
            sig.apply(&mut st, &mut an, &sim, &mut last, next_step);
            next_step += Sim::STEP_MS;
        }
        an.tick(&mut st, now);
        scene.update(&st);
        let damage = scene.take_damage(4);
        share += damage.iter().map(|d| d.area()).sum::<u64>() as f64 / (scene.width * scene.height) as f64;
        if full {
            r.render(&scene, &mut pm, &[scene.full_rect()]);
        } else {
            r.render(&scene, &mut pm, &damage);
        }
        times.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    println!(
        "{{\"mode\":\"headless-{}\",\"repaint\":\"{}\",\"frames\":{frames},\"avg_dirty_share\":{:.3},\"render\":{}}}",
        r.name(),
        if full { "full" } else { "dirty" },
        share / frames as f64,
        stats(&mut times)
    );
    Ok(())
}
