//! Hot reload time (phase-2/05), headless:
//!
//!   reload_bench [N]
//!
//! For the dashboard (examples/ui/dashboard.gp) and the kit gallery
//! (examples/ui/gallery.gp): N reloads (default 50) of the unchanged files.
//! `reload` is `Ui::reload` (read, check, rebuild, first frame); `to_pixels`
//! adds a full CPU render of the new scene. Prints JSON.

use glidepane::demo::shared_fonts;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;
use std::time::Instant;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn main() -> Result<(), String> {
    let n: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(50).max(1);
    let mut cpu = CpuRenderer::new(Fonts::inter().map_err(|e| e.to_string())?, 0);
    let mut out = vec![];
    for file in ["dashboard.gp", "gallery.gp"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui").join(file);
        let mut ui = Ui::load(&path, None, shared_fonts()?)
            .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
        ui.frame(0.0);
        let (mut reload, mut pixels, mut files, mut kept) = (vec![], vec![], 0, 0);
        for i in 0..n {
            let t = Instant::now();
            let r = ui.reload(1000.0 * (i + 1) as f64).map_err(|e| e[0].to_string())?;
            let s = ui.scene();
            let mut pm = Pixmap::new(s.width, s.height);
            cpu.render(s, &mut pm, &[s.full_rect()]);
            pixels.push(t.elapsed().as_secs_f64() * 1000.0);
            reload.push(r.ms);
            (files, kept) = (r.files, r.kept);
        }
        out.push(format!(
            "{{\"file\":\"{file}\",\"files\":{files},\"kept\":{kept},\"reloads\":{n},\"reload\":{},\"to_pixels\":{}}}",
            stats(&mut reload),
            stats(&mut pixels)
        ));
    }
    println!("{{\"arch\":\"{}\",\"screens\":[{}]}}", std::env::consts::ARCH, out.join(","));
    Ok(())
}
