//! Scenes shared by the CPU tests and the GPU tests (phase-1/06b).
#![allow(dead_code)]

use glidepane::core::Color;
use glidepane::core::anim::{Animator, Easing, Step};
use glidepane::core::kurbo::RoundedRect;
use glidepane::core::reactive::Store;
use glidepane::core::scene::{NodeKind, Scene};
use glidepane::ui::Ui;
use std::path::Path;

fn square(x: f64, y: f64, w: f64, h: f64, c: Color) -> NodeKind {
    NodeKind::Rect { rect: RoundedRect::new(x, y, x + w, y + h, 0.0), fill: Some(c.into()), border: None }
}

/// Keyframes (white, row 1), a sequence (green, row 2) and a stagger of
/// five bars (blue), all started at 0 and ticked to `t` ms.
pub fn motion_core(t: f64) -> Scene {
    let mut st = Store::new();
    let mut s = Scene::new(300, 200, Color::rgb(0, 0, 0));
    let (a, b) = (st.signal(0.0f64), st.signal(10.0f64));
    let bars: Vec<_> = (0..5).map(|_| st.signal(0.0f64)).collect();
    let n = s.add(Scene::ROOT, square(0.0, 0.0, 0.0, 0.0, Color::rgb(0, 0, 0)));
    s.bind(n, move |t, n| n.kind = square(*t.get(a), 10.0, 30.0, 30.0, Color::rgb(255, 255, 255)));
    let n = s.add(Scene::ROOT, square(0.0, 0.0, 0.0, 0.0, Color::rgb(0, 0, 0)));
    s.bind(n, move |t, n| n.kind = square(*t.get(b), 60.0, 30.0, 30.0, Color::rgb(0, 255, 0)));
    for (i, h) in bars.iter().copied().enumerate() {
        let x = 10.0 + i as f64 * 40.0;
        let n = s.add(Scene::ROOT, square(0.0, 0.0, 0.0, 0.0, Color::rgb(0, 0, 0)));
        s.bind(n, move |t, n| {
            let hh = *t.get(h) * 80.0;
            n.kind = square(x, 190.0 - hh, 30.0, hh, Color::rgb(0, 0, 255));
        });
    }
    let mut an = Animator::new();
    an.keyframes(&st, a, &[(0.0, 10.0), (150.0, 200.0), (300.0, 100.0)], Easing::Linear, 0.0);
    let lin = Easing::Linear;
    an.sequence(
        &st,
        b,
        &[
            Step { to: 200.0, duration: 100.0, easing: lin },
            Step { to: 200.0, duration: 100.0, easing: lin },
            Step { to: 10.0, duration: 100.0, easing: Easing::EaseOut },
        ],
        0.0,
    );
    an.stagger(&st, &bars, 1.0, 60.0, 120.0, lin, 0.0);
    an.tick(&mut st, t);
    s.update(&st);
    s
}

pub fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// examples/ui/effects.gp (shadow, blur).
pub fn effects() -> Ui {
    let mut ui = Ui::load(&root().join("examples/ui/effects.gp"), None, glidepane::demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>()));
    ui.frame(0.0);
    ui
}

/// examples/ui/pages.gp: Home, then `show("Settings", transition)` at 0 ms,
/// ticked to `t` ms.
pub fn pages_at(transition: glidepane::ui::Transition, t: f64) -> Ui {
    let mut ui = Ui::load(&root().join("examples/ui/pages.gp"), None, glidepane::demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>()));
    ui.frame(0.0);
    assert!(ui.show("Settings", transition));
    ui.frame(0.0);
    if t > 0.0 {
        ui.frame(t);
    }
    ui
}
