//! Frame time of a screen with the kit components (examples/ui/kitbench.gp),
//! next to the Phase 1 dashboard (examples/ui/dashboard.gp with its
//! simulation), headless, in one process:
//!
//!   kit_bench --bench N [--gpu]
//!
//! Every 30 frames (0.5 s) the script changes one thing on the kit screen:
//! progress, gauge, chart data, list length, tab, toggle, slider, text,
//! scroll, a dropdown opened and closed, a tooltip, the dialog, a toast.
//! Prints JSON: per screen the `Ui::frame` time, the damage-only render time
//! (CPU, and GPU with `--gpu`, built with `--features gpu`) and damage share.

use glidepane::demo::{Sim, shared_fonts};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn load(file: &str) -> Result<Ui, String> {
    // on a board the source tree is not there: the screens of the working folder
    let local = Path::new("examples/ui");
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui");
    let path = if local.is_dir() { local.to_path_buf() } else { built }.join(file);
    Ui::load(&path, None, shared_fonts()?).map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))
}

fn list(n: usize, f: impl Fn(usize) -> Value) -> Value {
    Value::List(Rc::new((0..n).map(f).collect()))
}

/// Change `k` of the kit screen's script.
fn script(ui: &mut Ui, k: usize) {
    let x = k as f64;
    match k % 12 {
        0 => drop(ui.set("done", (x * 0.37) % 1.0)),
        1 => drop(ui.set("load", 0.3 + (x * 0.23) % 0.7)),
        2 => drop(ui.set("temps", list(10, |i| Value::Num(0.2 + 0.6 * ((i + k) as f64 * 0.7).sin().abs())))),
        3 => drop(ui.set("lines", list(3 + k % 4, |i| Value::Str(format!("Line {}", i + 1))))),
        4 => drop(ui.set("tab", (k / 12 % 3) as f64)),
        5 => drop(ui.set("pump", (k / 12).is_multiple_of(2))),
        6 => drop(ui.set("feed", (x * 0.17) % 1.0)),
        7 => drop(ui.set("name", format!("Operator {k}"))),
        8 => ui.wheel(100.0, 300.0, 0.0, if (k / 12).is_multiple_of(2) { 60.0 } else { -60.0 }),
        9 => {
            // open the dropdown (it closes with the next press elsewhere)
            ui.pointer(600.0, 32.0, true);
            ui.pointer(600.0, 32.0, false);
        }
        10 => {
            ui.pointer(700.0, 470.0, true); // closes the dropdown
            ui.pointer(320.0, 260.0, false); // hover: the tooltip
        }
        _ => {
            ui.pointer(790.0, 470.0, false);
            ui.set("ask", (k / 12).is_multiple_of(2));
            ui.set("msg", if k / 12 % 2 == 1 { format!("Batch {k} finished") } else { String::new() });
        }
    }
}

struct Run {
    update: Vec<f64>,
    cpu: Vec<f64>,
    gpu: Vec<f64>,
    share: f64,
}

/// Runs `frames` frames at 60 Hz; `tick(ui, frame, now)` feeds the screen.
fn run(mut ui: Ui, frames: usize, gpu: bool, mut tick: impl FnMut(&mut Ui, usize, f64)) -> Result<Run, String> {
    let (w, h) = (ui.scene().width, ui.scene().height);
    let first = ui.frame(0.0);
    let mut cpu_r = CpuRenderer::new(Fonts::inter()?, 0);
    let mut pm = Pixmap::new(w, h);
    cpu_r.render(ui.scene(), &mut pm, &first);
    let mut gpu_r = if gpu { Some(gpu_renderer()?) } else { None };
    let mut gpm = Pixmap::new(w, h);
    if let Some(g) = gpu_r.as_mut() {
        g.render(ui.scene(), &mut gpm, &first);
    }
    let mut out = Run { update: vec![], cpu: vec![], gpu: vec![], share: 0.0 };
    for f in 1..=frames {
        let now = f as f64 * 1000.0 / 60.0;
        let t = Instant::now();
        tick(&mut ui, f, now);
        let damage = ui.frame(now);
        out.update.push(t.elapsed().as_secs_f64() * 1e3);
        out.share += damage.iter().map(|d| d.area()).sum::<u64>() as f64 / (w * h) as f64;
        let t = Instant::now();
        cpu_r.render(ui.scene(), &mut pm, &damage);
        out.cpu.push(t.elapsed().as_secs_f64() * 1e3);
        if let Some(g) = gpu_r.as_mut() {
            let t = Instant::now();
            g.render(ui.scene(), &mut gpm, &damage);
            out.gpu.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    out.share /= frames as f64;
    Ok(out)
}

#[cfg(feature = "gpu")]
fn gpu_renderer() -> Result<glidepane::render::gpu::GpuRenderer, String> {
    use glidepane::render::gpu::{GpuRenderer, wgpu};
    GpuRenderer::headless(Fonts::inter()?, wgpu::Backends::VULKAN | wgpu::Backends::GL)
}

#[cfg(not(feature = "gpu"))]
fn gpu_renderer() -> Result<CpuRenderer, String> {
    Err("built without --features gpu".into())
}

fn json(name: &str, mut r: Run) -> String {
    let gpu = if r.gpu.is_empty() { "null".into() } else { stats(&mut r.gpu) };
    format!(
        "\"{name}\":{{\"ui_frame\":{},\"render_cpu\":{},\"render_gpu\":{gpu},\"avg_dirty_share\":{:.4}}}",
        stats(&mut r.update),
        stats(&mut r.cpu),
        r.share
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let frames = args.iter().position(|a| a == "--bench").and_then(|i| args.get(i + 1)).and_then(|n| n.parse().ok());
    let Some(frames) = frames else {
        eprintln!("usage: kit_bench --bench N [--gpu]");
        std::process::exit(2);
    };
    let gpu = args.iter().any(|a| a == "--gpu");
    let result = (|| -> Result<String, String> {
        let kit = run(load("kitbench.gp")?, frames, gpu, |ui, f, _| {
            if f % 30 == 0 {
                script(ui, f / 30);
            }
        })?;
        let mut sim = Sim::default();
        let mut next = Sim::STEP_MS;
        let dash = run(load("dashboard.gp")?, frames, gpu, |ui, _, now| {
            while next <= now {
                sim.step();
                ui.set("rpm", sim.rpm());
                ui.set("samples", sim.samples.clone());
                next += Sim::STEP_MS;
            }
        })?;
        Ok(format!("{{\"frames\":{frames},{},{}}}", json("kit", kit), json("dashboard", dash)))
    })();
    match result {
        Ok(j) => println!("{j}"),
        Err(e) => {
            eprintln!("kit_bench: {e}");
            std::process::exit(1);
        }
    }
}
