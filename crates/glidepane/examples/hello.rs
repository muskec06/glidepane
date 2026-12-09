//! Renders a tiny scene headlessly and writes a PNG.
//! `cargo run -p glidepane --example hello -- /tmp/hello.png`

use glidepane::core::{Color, Rect, Scene};
use glidepane::render::{ReferenceRenderer, Renderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: hello <out.png>")?;
    let mut scene = Scene::new(160, 90, Color::rgb(0x0f, 0x17, 0x2a));
    scene.fill_rect(Rect::new(16.0, 16.0, 128.0, 58.0), Color::rgb(0x38, 0xbd, 0xf8));
    std::fs::write(&out, ReferenceRenderer.render(&scene).encode_png()?)?;
    eprintln!("wrote {out}");
    Ok(())
}
