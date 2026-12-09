use glidepane_core::{Color, Rect, Scene};
use glidepane_render::snapshot::{Tolerance, assert_snapshot};
use glidepane_render::{ReferenceRenderer, Renderer};

/// Trivial snapshot: proves the harness end to end (render, encode, compare).
#[test]
fn reference_rects() {
    let mut scene = Scene::new(64, 40, Color::rgb(0x0f, 0x17, 0x2a));
    scene
        .fill_rect(Rect::new(4.0, 4.0, 36.0, 20.0), Color::rgb(0x38, 0xbd, 0xf8))
        .fill_rect(Rect::new(24.0, 14.0, 36.0, 22.0), Color::rgba(0xf4, 0x3f, 0x5e, 160));
    assert_snapshot("reference_rects", &ReferenceRenderer.render(&scene), Tolerance::EXACT);
}
