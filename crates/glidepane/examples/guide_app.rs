//! The app side of examples/guide/status.gp (docs/guide/getting-started.md):
//! load the screen, feed it values, read what the user changed, render a PNG.
//! `cargo run -p glidepane --example guide_app -- /tmp/status.png`

use glidepane::demo::shared_fonts;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: guide_app <out.png>")?;
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/status.gp");
    let mut ui = Ui::load(&file, None, shared_fonts()?).map_err(|e| format!("{e:?}"))?;

    // `in` values come from the app; the screen redraws what reads them.
    ui.set("temp", 31.2);
    // `out` values are changed by the screen; the app reads them.
    ui.pointer(40.0, 76.0, true); // press the pump toggle
    ui.pointer(40.0, 76.0, false);
    ui.frame(1000.0);
    println!("pump: {:?}", ui.get("pump"));

    let scene = ui.scene();
    let mut pm = Pixmap::new(scene.width, scene.height);
    CpuRenderer::new(Fonts::inter()?, 0).render(scene, &mut pm, &[scene.full_rect()]);
    std::fs::write(&out, pm.encode_png()?)?;
    Ok(())
}
