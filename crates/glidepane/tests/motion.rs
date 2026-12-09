//! phase-1/06b: keyframes, sequence, stagger (core Animator) and the
//! shadow / blur effects, by number and by CPU snapshot (tests/gpu.rs draws
//! the same on the GPU).

mod common;

use glidepane::core::scene::Scene;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn draw(s: &Scene) -> Pixmap {
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

fn rgb(pm: &Pixmap, x: u32, y: u32) -> [u8; 3] {
    let p = pm.pixel(x, y);
    [p[0], p[1], p[2]]
}

#[test]
fn keyframes_sequence_stagger_at_fixed_times() {
    let pm = draw(&common::motion_core(0.0));
    assert_eq!(rgb(&pm, 25, 25), [255, 255, 255], "keyframes start at 10");
    assert_eq!(rgb(&pm, 25, 75), [0, 255, 0], "sequence starts at 10");
    assert_eq!(rgb(&pm, 25, 185), [0, 0, 0], "no bar yet");
    assert_snapshot("motion_core_t000", &pm, ARCH);

    let pm = draw(&common::motion_core(150.0));
    assert_eq!(rgb(&pm, 215, 25), [255, 255, 255], "keyframe at 150 ms: x 200");
    assert_eq!(rgb(&pm, 215, 75), [0, 255, 0], "sequence holds at 200");
    // stagger: bar i starts at i * 60 ms, 120 ms long → 1, 0.75, 0.25, 0, 0
    assert_eq!(rgb(&pm, 25, 115), [0, 0, 255]);
    assert_eq!(rgb(&pm, 65, 135), [0, 0, 255]);
    assert_eq!(rgb(&pm, 65, 125), [0, 0, 0]);
    assert_eq!(rgb(&pm, 105, 175), [0, 0, 255]);
    assert_eq!(rgb(&pm, 105, 165), [0, 0, 0]);
    assert_eq!(rgb(&pm, 145, 185), [0, 0, 0]);
    assert_snapshot("motion_core_t150", &pm, ARCH);

    let pm = draw(&common::motion_core(300.0));
    assert_eq!(rgb(&pm, 115, 25), [255, 255, 255], "last keyframe: x 100");
    assert_eq!(rgb(&pm, 25, 75), [0, 255, 0], "sequence back at 10");
    assert_eq!(rgb(&pm, 185, 155), [0, 0, 255], "last bar half way (starts at 240 ms)");
    assert_eq!(rgb(&pm, 185, 145), [0, 0, 0]);
    assert_snapshot("motion_core_t300", &pm, ARCH);
}

#[test]
fn shadow_and_blur_from_gp() {
    let ui = common::effects();
    let pm = draw(ui.scene());
    // Rect body is solid; the shadow darkens white below it and fades out.
    assert_eq!(rgb(&pm, 70, 60), [0x33, 0x66, 0xff]);
    let below = rgb(&pm, 70, 106)[0];
    assert!(below < 200, "shadow under the rect: {below}");
    assert_eq!(rgb(&pm, 70, 140), [255, 255, 255], "far from the shadow");
    assert!(rgb(&pm, 10, 60)[0] > rgb(&pm, 126, 60)[0], "shadow offset to the right");
    // Blur: the centre stays red, the edge is a mix, far outside is white.
    let c = rgb(&pm, 220, 70);
    assert!(c[0] > 240 && c[1] < 80, "centre {c:?}");
    let e = rgb(&pm, 180, 70);
    assert!(e[1] > 80 && e[1] < 200, "edge blended {e:?}");
    assert!(rgb(&pm, 165, 25)[1] > 245, "outside");
    assert_snapshot("effects", &pm, ARCH);
}
