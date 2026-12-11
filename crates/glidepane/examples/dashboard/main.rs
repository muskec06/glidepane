//! The reference dashboard on Glidepane, with the measurement modes of
//! bench/slint-dash:
//!   dashboard [--gpu]                      window (see window.rs)
//!   dashboard --png out.png [--at MS] [--gpu]
//!   dashboard --dump out.json [--at MS]    scene dump of a `.gp` screen
//!                                          (`-` for stdout, phase-2/06a)
//!   dashboard --lint [--at MS]             lints of a `.gp` screen (exit 1
//!                                          when there are any, phase-2/06b)
//!   dashboard --bench N [--gpu] [--full]   headless, N frames at 60 Hz
//! The screen is examples/ui/dashboard.gp; `--gp FILE [--screen NAME]` another,
//! `--rust` the Rust-built one (demo.rs). `--gpu` needs `--features gpu`.
//! Output: JSON lines on stdout.

use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use std::time::Instant;

mod anim;
mod gp;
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
    let mut screen = gp::Screen::from_args(has("--rust"), val("--gp").as_deref(), val("--screen").as_deref())?;
    if let Some(at) = val("--at") {
        screen.seek(at.parse().map_err(|e| format!("--at: {e}"))?);
    }
    if has("--lint") {
        let gp::Screen::Gp(g) = &screen else { return Err("--lint needs a .gp screen".into()) };
        let lints = g.ui.lint();
        println!("{{\"lints\":{}}}", glidepane::ui::lints_json(&lints));
        if !lints.is_empty() {
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(out) = val("--dump") {
        let gp::Screen::Gp(g) = &screen else { return Err("--dump needs a .gp screen".into()) };
        let json = g.ui.dump();
        return if out == "-" {
            println!("{json}");
            Ok(())
        } else {
            std::fs::write(&out, json + "\n").map_err(|e| e.to_string())
        };
    }
    if val("--png").is_none() && val("--bench").is_none() {
        return window::run(gpu, screen);
    }
    let mut r = renderer(gpu, val("--png").is_some())?;
    let (w, h) = (screen.scene().width, screen.scene().height);
    let mut pm = Pixmap::new(w, h);
    r.render(screen.scene(), &mut pm, &[screen.scene().full_rect()]);
    if let Some(out) = val("--png") {
        std::fs::write(&out, pm.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let frames: usize =
        val("--bench").ok_or("usage: dashboard --png out.png | --bench N")?.parse().map_err(|e| format!("{e}"))?;
    let full = has("--full");
    let (mut times, mut share) = (Vec::with_capacity(frames), 0.0);
    for f in 1..=frames {
        let t0 = Instant::now();
        let damage = screen.advance(Some(f as f64 * 1000.0 / 60.0));
        share += damage.iter().map(|d| d.area()).sum::<u64>() as f64 / (w * h) as f64;
        let regions = if full { vec![screen.scene().full_rect()] } else { damage };
        r.render(screen.scene(), &mut pm, &regions);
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
