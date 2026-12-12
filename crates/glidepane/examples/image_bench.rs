//! Cost of an app image updated every frame (phase-4/01i), headless:
//!
//!   image_bench [N]
//!
//! A 640 x 480 RGBA frame (a camera or decoded video in a real app) goes to
//! `Ui::set_image` N times (default 600) on an 800 x 480 screen, drawn 1:1
//! and shrunk into 320 x 240. `update` is set_image + frame (bindings,
//! damage); `draw` is the CPU render of the damaged region. Making the
//! frame's pixels is not counted. Prints JSON.

use glidepane::demo::shared_fonts;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::time::Instant;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn main() -> Result<(), String> {
    let n: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(600).max(1);
    let dir = std::env::temp_dir().join(format!("gp-image-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut cpu = CpuRenderer::new(Fonts::inter().map_err(|e| e.to_string())?, 0);
    let mut out = vec![];
    for (name, size) in [("1:1", "640, 480"), ("shrunk", "320, 240")] {
        let file = dir.join("s.gp");
        let src = format!(
            "screen S {{\n  size: 800, 480; fill: #101418\n  image \"@cam\" {{ at: 0, 0; size: {size}; fit: fill }}\n  rect {{ at: 660, 20; size: 120, 40; radius: 8; fill: #2b6cb0 }}\n}}\n"
        );
        std::fs::write(&file, src).map_err(|e| e.to_string())?;
        let mut ui = Ui::load(&file, None, shared_fonts()?)
            .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
        let s = ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        let (mut update, mut draw, mut pixels) = (vec![], vec![], 0u64);
        for i in 0..n {
            let mut frame = Pixmap::new(640, 480);
            for (j, px) in frame.data.chunks_mut(4).enumerate() {
                let (x, y) = (j % 640, j / 640);
                px.copy_from_slice(&[(x + i) as u8, (y + 2 * i) as u8, (x ^ y) as u8, 255]);
            }
            let t = Instant::now();
            ui.set_image("cam", frame);
            let damage = ui.frame(i as f64 * 16.7);
            let t1 = Instant::now();
            cpu.render(ui.scene(), &mut pm, &damage);
            let t2 = Instant::now();
            update.push((t1 - t).as_secs_f64() * 1000.0);
            draw.push((t2 - t1).as_secs_f64() * 1000.0);
            pixels += damage.iter().map(|r| r.w as u64 * r.h as u64).sum::<u64>();
        }
        out.push(format!(
            "{{\"case\":\"{name}\",\"frames\":{n},\"damaged_px_per_frame\":{},\"update\":{},\"draw\":{}}}",
            pixels / n as u64,
            stats(&mut update),
            stats(&mut draw)
        ));
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("{{\"arch\":\"{}\",\"image\":[640,480],\"cases\":[{}]}}", std::env::consts::ARCH, out.join(","));
    Ok(())
}
