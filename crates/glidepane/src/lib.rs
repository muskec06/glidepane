//! Glidepane: a GUI toolkit for embedded Linux and the desktop. Engine core
//! (scene, renderers, layout); the UI language is the glidepane-lang crate.

pub use glidepane_core as core;
pub use glidepane_layout as layout;
pub use glidepane_render as render;

pub mod control;
pub mod demo;
pub mod input;
pub mod kms;
pub mod mcp;
pub mod session;
pub mod ui;

/// Measures layout text with the renderer's fonts (for `layout::Layout::compute`).
pub fn measure_with(fonts: &mut render::Fonts) -> impl FnMut(&layout::TextStyle, Option<f32>) -> (f32, f32) + '_ {
    move |t, max| {
        let (w, h, _) = fonts.measure(&t.text, max, t.size, t.weight, t.lines);
        (w, h)
    }
}
