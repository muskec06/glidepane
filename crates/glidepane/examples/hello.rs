//! Renders the kitchen-sink scene headlessly and writes a PNG.
//! `cargo run -p glidepane --example hello -- /tmp/hello.png`

use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: hello <out.png>")?;
    let scene = glidepane::demo::kitchen_sink();
    let mut r = CpuRenderer::new(Fonts::inter()?, 0);
    let mut pm = Pixmap::new(scene.width, scene.height);
    r.render(&scene, &mut pm, &[scene.full_rect()]);
    std::fs::write(&out, pm.encode_png()?)?;
    eprintln!("wrote {out}");
    Ok(())
}
