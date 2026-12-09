//! phase-0/03 renderer spike. Draws the reference dashboard with one
//! candidate renderer, headless, and prints measurements as JSON.
//!
//! render-spike <cpu|cpu-mt|vello-gpu|femtovg> [--frames N] [--png out.png]
//!   [--fonts DIR] [--backend B]   vello-gpu: gl|vulkan; femtovg: gles2|gles3|gl

#[cfg(feature = "cpu")]
mod cpu;
mod dash;
#[cfg(feature = "femtovg")]
mod femto;
mod text;
#[cfg(any(feature = "cpu", feature = "vello-gpu"))]
mod vello_common_draw;
#[cfg(feature = "vello-gpu")]
mod vgpu;

use std::time::Instant;

struct Args {
    renderer: String,
    frames: usize,
    png: Option<String>,
    fonts: String,
    backend: String,
}

fn args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let mut a = Args {
        renderer: it.next().ok_or("usage: render-spike <renderer> [options]")?,
        frames: 300,
        png: None,
        fonts: "/usr/share/fonts/opentype/inter".into(),
        backend: "gl".into(),
    };
    while let Some(k) = it.next() {
        let v = it.next().ok_or(format!("{k} needs a value"))?;
        match k.as_str() {
            "--frames" => a.frames = v.parse().map_err(|e| format!("--frames: {e}"))?,
            "--png" => a.png = Some(v),
            "--fonts" => a.fonts = v,
            "--backend" => a.backend = v,
            _ => return Err(format!("unknown option {k}")),
        }
    }
    Ok(a)
}

trait Spike {
    /// Draws one frame and waits until it is finished.
    fn frame(&mut self, ops: &[dash::Op]);
    /// Straight RGBA8 of the last frame.
    fn pixels(&mut self) -> Vec<u8>;
    fn info(&self) -> String;
}

#[cfg(feature = "cpu")]
impl Spike for (cpu::Cpu, u16) {
    fn frame(&mut self, ops: &[dash::Op]) {
        self.0.render(ops)
    }
    fn pixels(&mut self) -> Vec<u8> {
        self.0.rgba()
    }
    fn info(&self) -> String {
        format!("vello_cpu, {} extra threads", self.1)
    }
}

#[cfg(feature = "vello-gpu")]
impl Spike for vgpu::VelloGpu {
    fn frame(&mut self, ops: &[dash::Op]) {
        self.render(ops)
    }
    fn pixels(&mut self) -> Vec<u8> {
        self.rgba()
    }
    fn info(&self) -> String {
        format!("vello_gpu on wgpu: {}", self.adapter.replace('"', "'"))
    }
}

#[cfg(feature = "femtovg")]
impl Spike for femto::Femto {
    fn frame(&mut self, ops: &[dash::Op]) {
        self.render(ops)
    }
    fn pixels(&mut self) -> Vec<u8> {
        self.rgba()
    }
    fn info(&self) -> String {
        format!("femtovg on {}", self.api.replace('"', "'"))
    }
}

fn make(a: &Args, fonts: &text::Fonts) -> Result<Box<dyn Spike>, String> {
    match a.renderer.as_str() {
        #[cfg(feature = "cpu")]
        "cpu" => Ok(Box::new((cpu::Cpu::new(0), 0u16))),
        #[cfg(feature = "cpu")]
        "cpu-mt" => Ok(Box::new((cpu::Cpu::new(3), 3u16))),
        #[cfg(feature = "vello-gpu")]
        "vello-gpu" => Ok(Box::new(vgpu::VelloGpu::new(&a.backend)?)),
        #[cfg(feature = "femtovg")]
        "femtovg" => Ok(Box::new(femto::Femto::new(&a.backend, &fonts.files)?)),
        other => Err(format!("renderer {other:?} not built in")),
    }
}

fn pct(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn main() {
    if let Err(e) = run() {
        eprintln!("render-spike: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let start = Instant::now();
    if std::env::args().nth(1).as_deref() == Some("compare") {
        return compare();
    }
    let a = args()?;
    let mut fonts = text::Fonts::load(&a.fonts)?;
    let mut spike = make(&a, &fonts)?;
    let mut sim = dash::Sim::default();
    let ops = dash::shape(dash::build(&sim), &mut fonts);
    spike.frame(&ops);
    let first_frame_ms = start.elapsed().as_secs_f64() * 1e3;
    if let Some(path) = &a.png {
        let pm = glidepane_render::Pixmap { width: dash::W, height: dash::H, data: spike.pixels() };
        std::fs::write(path, pm.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    let (mut build, mut render) = (Vec::new(), Vec::new());
    for _ in 0..a.frames {
        sim.step();
        let t0 = Instant::now();
        // display list + text shaping (a toolkit would cache unchanged text)
        let ops = dash::shape(dash::build(&sim), &mut fonts);
        let t1 = Instant::now();
        spike.frame(&ops);
        let t2 = Instant::now();
        build.push((t1 - t0).as_secs_f64() * 1e3);
        render.push((t2 - t1).as_secs_f64() * 1e3);
    }
    let stats = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            return "null".to_string();
        }
        format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", pct(v, 0.5), pct(v, 0.99), v[v.len() - 1])
    };
    println!(
        "{{\"renderer\":\"{}\",\"info\":\"{}\",\"frames\":{},\"first_frame_ms\":{:.1},\"display_list\":{},\"render\":{},\"max_rss_kb\":{}}}",
        a.renderer,
        spike.info(),
        a.frames,
        first_frame_ms,
        stats(&mut build),
        stats(&mut render),
        max_rss_kb()
    );
    Ok(())
}

fn max_rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM:")).map(|l| l.to_string()))
        .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        .unwrap_or(0)
}

/// `render-spike compare a.png b.png [diff.png]`: pixel difference as JSON.
fn compare() -> Result<(), String> {
    let p: Vec<String> = std::env::args().skip(2).collect();
    if p.len() < 2 {
        return Err("usage: render-spike compare a.png b.png [diff.png]".into());
    }
    let load = |f: &str| glidepane_render::Pixmap::decode_png(&std::fs::read(f).map_err(|e| format!("{f}: {e}"))?);
    let (a, b) = (load(&p[0])?, load(&p[1])?);
    let (d, image) = glidepane_render::snapshot::compare(&a, &b).ok_or("sizes differ")?;
    if let Some(out) = p.get(2) {
        std::fs::write(out, image.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    println!(
        "{{\"a\":\"{}\",\"b\":\"{}\",\"max_channel\":{},\"mean_channel\":{:.3},\"differing_share\":{:.4},\"share_above_8\":{:.4},\"within_cross_renderer\":{}}}",
        p[0],
        p[1],
        d.max_channel,
        d.mean_channel,
        d.differing_share(),
        d.share_above(8),
        d.within(glidepane_render::snapshot::Tolerance::CROSS_RENDERER)
    );
    Ok(())
}

#[cfg(all(test, feature = "cpu"))]
mod tests {
    use super::*;
    use glidepane_render::snapshot::{Tolerance, assert_snapshot};

    /// The reference dashboard from vello_cpu. SIMD paths differ slightly
    /// between x86_64 and arm64, hence the small tolerance.
    #[test]
    fn dashboard_vello_cpu() {
        let dir = std::env::var("GLIDEPANE_FONTS").unwrap_or_else(|_| "/usr/share/fonts/opentype/inter".into());
        let mut fonts = text::Fonts::load(&dir).expect("Inter fonts (apt install fonts-inter, or set GLIDEPANE_FONTS)");
        let mut cpu = cpu::Cpu::new(0);
        cpu.render(&dash::shape(dash::build(&dash::Sim::default()), &mut fonts));
        let pm = glidepane_render::Pixmap { width: dash::W, height: dash::H, data: cpu.rgba() };
        assert_snapshot("dashboard_vello_cpu", &pm, Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 });
    }
}
