//! Scenes used by tests, examples and measurements. Positions are explicit
//! (no layout engine yet). The gauge is the reference dashboard's gauge.

use glidepane_core::Color;
use glidepane_core::kurbo::{Affine, Arc, BezPath, Point, Rect, RoundedRect, Shape, Vec2};
use glidepane_core::reactive::{Signal, Store};
use glidepane_core::scene::{Align, ImageData, ImagePixels, NodeKind, Paint, Scene, StrokeStyle};

pub const BG: Color = Color::hex(0x0c0f14);
pub const PANEL: Color = Color::hex(0x151a22);
pub const LINE: Color = Color::hex(0x232a35);
pub const TEXT: Color = Color::hex(0xe8ecf2);
pub const DIM: Color = Color::hex(0x8591a3);
pub const ACCENT: Color = Color::hex(0x2fd6a3);
pub const WARN: Color = Color::hex(0xffb547);
pub const DANGER: Color = Color::hex(0xff5d5d);

pub fn rr(x: f64, y: f64, w: f64, h: f64, r: f64) -> RoundedRect {
    RoundedRect::new(x, y, x + w, y + h, r)
}

pub fn panel(x: f64, y: f64, w: f64, h: f64, r: f64) -> NodeKind {
    NodeKind::Rect { rect: rr(x, y, w, h, r), fill: Some(PANEL.into()), border: Some((1.0, LINE)) }
}

#[allow(clippy::too_many_arguments)]
pub fn text(s: &str, x: f64, y: f64, w: f64, size: f32, weight: f32, color: Color, align: Align) -> NodeKind {
    NodeKind::Text { text: s.into(), origin: Point::new(x, y), width: w, size, weight, color, align }
}

fn arc(center: Point, r: f64, start_deg: f64, sweep_deg: f64) -> BezPath {
    Arc::new(center, Vec2::new(r, r), start_deg.to_radians(), sweep_deg.to_radians(), 0.0).into_path(0.1)
}

fn stroke(path: BezPath, width: f64, color: Color) -> NodeKind {
    NodeKind::Path { path, fill: None, stroke: Some(StrokeStyle { width, color, round: true }) }
}

/// Gauge panel at (x, y), 290x316, driven by `value` (0..1).
pub fn gauge(scene: &mut Scene, value: Signal<f64>, x: f64, y: f64) {
    let (w, h) = (290.0, 316.0);
    let root = Scene::ROOT;
    scene.add(root, panel(x, y, w, h, 14.0));
    let c = Point::new(x + w / 2.0, y + 22.0 + 115.0);
    scene.add(root, stroke(arc(c, 95.0, 135.0, 270.0), 16.0, LINE));
    let tone = |v: f64| {
        if v > 0.85 {
            DANGER
        } else if v > 0.7 {
            WARN
        } else {
            ACCENT
        }
    };
    let bar = scene.add(root, stroke(BezPath::new(), 16.0, ACCENT));
    scene.bind(bar, move |t, n| {
        let v = t.get(value).clamp(0.0, 1.0);
        n.kind = stroke(arc(c, 95.0, 135.0, v * 270.0), 16.0, tone(v));
    });
    let needle = scene.add(root, stroke(BezPath::new(), 3.0, TEXT));
    scene.bind(needle, move |t, n| {
        let end = (135.0 + t.get(value).clamp(0.0, 1.0) * 270.0f64).to_radians();
        let mut p = BezPath::new();
        p.move_to(c + Vec2::new(52.0 * end.cos(), 52.0 * end.sin()));
        p.line_to(c + Vec2::new(78.0 * end.cos(), 78.0 * end.sin()));
        n.kind = stroke(p, 3.0, TEXT);
    });
    let number = scene.add(root, text("", x, y + 104.0, w, 44.0, 700.0, TEXT, Align::Center));
    scene.bind(number, move |t, n| {
        let s = format!("{}", (t.get(value).clamp(0.0, 1.0) * 3000.0).round());
        n.kind = text(&s, x, y + 104.0, w, 44.0, 700.0, TEXT, Align::Center);
    });
    scene.add(root, text("RPM", x, y + 158.0, w, 13.0, 500.0, DIM, Align::Center));
    scene.add(root, text("Spindle speed · limit 3000", x, y + h - 34.0, w, 13.0, 400.0, DIM, Align::Center));
}

/// 800x480: the gauge plus the dashboard's static parts.
pub fn dashboard(store: &mut Store) -> (Scene, Signal<f64>) {
    let mut s = Scene::new(800, 480, BG);
    let v = store.signal(0.42);
    let root = Scene::ROOT;
    s.add(root, text("Line 3 · Spindle A", 20.0, 14.0, 300.0, 16.0, 600.0, TEXT, Align::Start));
    s.add(root, NodeKind::Rect { rect: rr(0.0, 47.0, 800.0, 1.0, 0.0), fill: Some(LINE.into()), border: None });
    gauge(&mut s, v, 20.0, 64.0);
    for (x, w, label, value) in [
        (326.0, 146.0, "Temperature", "68.4 °C"),
        (484.0, 146.0, "Pressure", "4.2 bar"),
        (642.0, 138.0, "Output", "1 284 pcs"),
    ] {
        s.add(root, panel(x, 64.0, w, 84.0, 14.0));
        s.add(root, text(label, x + 14.0, 78.0, w - 28.0, 12.0, 500.0, DIM, Align::Start));
        s.add(root, text(value, x + 14.0, 96.0, w - 28.0, 26.0, 600.0, TEXT, Align::Start));
    }
    s.add(root, panel(326.0, 160.0, 454.0, 220.0, 14.0));
    for (i, (label, primary)) in
        [("Pause", true), ("Recipe", false), ("Alarms", false), ("Stop", true)].iter().enumerate()
    {
        let x = 20.0 + i as f64 * 193.0;
        let fill = if *primary { if i == 3 { DANGER } else { ACCENT } } else { PANEL };
        s.add(
            root,
            NodeKind::Rect {
                rect: rr(x, 396.0, 181.0, 64.0, 12.0),
                fill: Some(fill.into()),
                border: (!primary).then_some((1.0, LINE)),
            },
        );
        let fg = if *primary { Color::hex(0x06231a) } else { TEXT };
        s.add(root, text(label, x, 418.0, 181.0, 15.0, 600.0, fg, Align::Center));
    }
    (s, v)
}

/// Every node kind and group feature once (static snapshot), 320x200.
pub fn kitchen_sink() -> Scene {
    let mut s = Scene::new(320, 200, BG);
    let root = Scene::ROOT;
    s.add(root, panel(8.0, 8.0, 150.0, 90.0, 12.0));
    s.add(
        root,
        NodeKind::Path {
            path: rr(170.0, 8.0, 140.0, 90.0, 20.0).to_path(0.1),
            fill: Some(Paint::Linear {
                start: Point::new(170.0, 8.0),
                end: Point::new(310.0, 98.0),
                stops: vec![(0.0, ACCENT), (1.0, Color::hex(0x2f6bd6))],
            }),
            stroke: Some(StrokeStyle { width: 2.0, color: TEXT, round: false }),
        },
    );
    s.add(root, text("Glidepane", 8.0, 30.0, 150.0, 22.0, 700.0, TEXT, Align::Center));
    // rotated, clipped, half-transparent group
    let g = s.add(
        root,
        NodeKind::Group {
            transform: Affine::translate((80.0, 150.0)) * Affine::rotate(0.3),
            clip: Some(rr(-60.0, -30.0, 120.0, 60.0, 10.0)),
            opacity: 0.6,
        },
    );
    s.add(g, NodeKind::Rect { rect: rr(-80.0, -40.0, 160.0, 80.0, 0.0), fill: Some(WARN.into()), border: None });
    s.add(g, text("clip", -60.0, -12.0, 120.0, 18.0, 600.0, BG, Align::Center));
    // 4x4 checker image, scaled up
    let mut rgba = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            let c = if (x + y) % 2 == 0 { DANGER } else { TEXT };
            rgba.extend([c.r, c.g, c.b, 255]);
        }
    }
    let img = ImageData(std::sync::Arc::new(ImagePixels { width: 4, height: 4, rgba }));
    s.add(root, NodeKind::Image { rect: Rect::new(200.0, 112.0, 280.0, 192.0), image: img });
    s
}

/// 320x120: a tweened bar and a spring-driven dot.
pub fn motion(store: &mut Store) -> (Scene, Signal<f64>, Signal<f64>) {
    let mut s = Scene::new(320, 120, BG);
    let bar = store.signal(0.0f64);
    let dot = store.signal(20.0f64);
    let root = Scene::ROOT;
    s.add(root, NodeKind::Rect { rect: rr(20.0, 20.0, 280.0, 16.0, 8.0), fill: Some(LINE.into()), border: None });
    let b =
        s.add(root, NodeKind::Rect { rect: rr(20.0, 20.0, 0.0, 16.0, 8.0), fill: Some(ACCENT.into()), border: None });
    s.bind(b, move |t, n| {
        let w = 280.0 * (*t.get(bar)).clamp(0.0, 1.0);
        n.kind = NodeKind::Rect { rect: rr(20.0, 20.0, w, 16.0, 8.0), fill: Some(ACCENT.into()), border: None };
    });
    let d =
        s.add(root, NodeKind::Rect { rect: rr(0.0, 60.0, 40.0, 40.0, 20.0), fill: Some(WARN.into()), border: None });
    s.bind(d, move |t, n| {
        let x = *t.get(dot);
        n.kind = NodeKind::Rect { rect: rr(x, 60.0, 40.0, 40.0, 20.0), fill: Some(WARN.into()), border: None };
    });
    (s, bar, dot)
}
