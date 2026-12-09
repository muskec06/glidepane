//! The reference dashboard (bench/slint-dash) as a renderer-independent
//! display list. Same 800x480 layout, colours and simulation formulas.

use kurbo::{Arc, BezPath, Point, Rect, RoundedRect, Shape, Vec2};

pub const W: u32 = 800;
pub const H: u32 = 480;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

const fn hex(v: u32) -> Rgba {
    Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

pub const BG: Rgba = hex(0x0c0f14);
pub const PANEL: Rgba = hex(0x151a22);
pub const LINE: Rgba = hex(0x232a35);
pub const TEXT: Rgba = hex(0xe8ecf2);
pub const DIM: Rgba = hex(0x8591a3);
pub const ACCENT: Rgba = hex(0x2fd6a3);
pub const WARN: Rgba = hex(0xffb547);
pub const DANGER: Rgba = hex(0xff5d5d);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug)]
pub enum Op {
    FillRRect {
        rect: RoundedRect,
        color: Rgba,
    },
    /// Border drawn inside the rectangle, like Slint's border-width.
    StrokeRRect {
        rect: RoundedRect,
        width: f64,
        color: Rgba,
    },
    /// Round caps and joins.
    StrokePath {
        path: BezPath,
        width: f64,
        color: Rgba,
    },
    /// Vertical linear gradient from `y0` (c0) to `y1` (c1).
    FillGradient {
        path: BezPath,
        y0: f64,
        y1: f64,
        c0: Rgba,
        c1: Rgba,
    },
    /// Text in a box: `x` is the box's left edge, `y` its top, `w` its width.
    Text {
        text: String,
        x: f64,
        y: f64,
        w: f64,
        size: f32,
        weight: f32,
        color: Rgba,
        align: Align,
    },
    /// Shaped text (see `shape`): what renderers draw.
    Glyphs {
        runs: Vec<crate::text::GlyphRun>,
        color: Rgba,
    },
}

/// Replaces every `Text` with shaped `Glyphs`, so renderers only rasterize.
pub fn shape(ops: Vec<Op>, fonts: &mut crate::text::Fonts) -> Vec<Op> {
    ops.into_iter()
        .map(|op| match op {
            Op::Text { text, x, y, w, size, weight, color, align } => {
                Op::Glyphs { runs: fonts.layout(&text, x, y, w, size, weight, align), color }
            }
            other => other,
        })
        .collect()
}

pub struct Sim {
    pub tick: u64,
    samples: Vec<f32>,
}

impl Default for Sim {
    fn default() -> Self {
        let mut sim = Sim { tick: 0, samples: Vec::new() };
        for _ in 0..120 {
            sim.step();
        }
        sim
    }
}

impl Sim {
    pub fn step(&mut self) {
        self.tick += 1;
        let t = self.tick as f32 * 0.033;
        let v = 0.5 + 0.28 * (t * 1.7).sin() + 0.14 * (t * 4.3).sin() + 0.06 * (t * 11.0).sin();
        self.samples.push(v.clamp(0.02, 0.98));
        if self.samples.len() > 120 {
            self.samples.remove(0);
        }
    }

    /// Gauge value; the Slint version eases toward it over 1 s. The spike
    /// draws the target directly (animation is phase-0/04's subject).
    pub fn rpm(&self) -> f64 {
        let k = (self.tick / 36) as f64;
        0.5 + 0.42 * (k * 2.1).sin()
    }
}

fn rr(x: f64, y: f64, w: f64, h: f64, r: f64) -> RoundedRect {
    RoundedRect::new(x, y, x + w, y + h, r)
}

fn panel(ops: &mut Vec<Op>, x: f64, y: f64, w: f64, h: f64, r: f64) {
    ops.push(Op::FillRRect { rect: rr(x, y, w, h, r), color: PANEL });
    ops.push(Op::StrokeRRect { rect: rr(x, y, w, h, r), width: 1.0, color: LINE });
}

#[allow(clippy::too_many_arguments)]
fn text(ops: &mut Vec<Op>, s: &str, x: f64, y: f64, w: f64, size: f32, weight: f32, color: Rgba, align: Align) {
    ops.push(Op::Text { text: s.to_string(), x, y, w, size, weight, color, align });
}

fn arc(center: Point, r: f64, start_deg: f64, sweep_deg: f64) -> BezPath {
    let a = Arc::new(center, Vec2::new(r, r), start_deg.to_radians(), sweep_deg.to_radians(), 0.0);
    a.into_path(0.1)
}

pub fn build(sim: &Sim) -> Vec<Op> {
    let mut ops = Vec::with_capacity(64);
    let t = sim.tick as f32 * 0.033;

    // status bar
    text(&mut ops, "Line 3 · Spindle A", 20.0, 14.0, 300.0, 16.0, 600.0, TEXT, Align::Left);
    ops.push(Op::FillRRect { rect: rr(640.0, 11.0, 96.0, 26.0, 13.0), color: Rgba(0x12, 0x35, 0x2b, 255) });
    ops.push(Op::FillRRect { rect: rr(650.0, 20.0, 8.0, 8.0, 4.0), color: ACCENT });
    text(&mut ops, "Running", 665.0, 16.0, 70.0, 12.0, 600.0, ACCENT, Align::Left);
    text(&mut ops, "14:32", 740.0, 15.0, 40.0, 14.0, 400.0, DIM, Align::Right);
    ops.push(Op::FillRRect { rect: rr(0.0, 47.0, 800.0, 1.0, 0.0), color: LINE });

    // gauge
    let (gx, gy, gw, gh) = (20.0, 64.0, 290.0, 316.0);
    panel(&mut ops, gx, gy, gw, gh, 14.0);
    let v = sim.rpm();
    let c = Point::new(gx + gw / 2.0, gy + 22.0 + 115.0);
    ops.push(Op::StrokePath { path: arc(c, 95.0, 135.0, 270.0), width: 16.0, color: LINE });
    let tone = if v > 0.85 {
        DANGER
    } else if v > 0.7 {
        WARN
    } else {
        ACCENT
    };
    ops.push(Op::StrokePath { path: arc(c, 95.0, 135.0, v * 270.0), width: 16.0, color: tone });
    let end = (135.0 + v * 270.0).to_radians();
    let mut needle = BezPath::new();
    needle.move_to(c + Vec2::new(52.0 * end.cos(), 52.0 * end.sin()));
    needle.line_to(c + Vec2::new(78.0 * end.cos(), 78.0 * end.sin()));
    ops.push(Op::StrokePath { path: needle, width: 3.0, color: TEXT });
    let rpm = format!("{}", (v * 3000.0).round());
    text(&mut ops, &rpm, gx, gy + 22.0 + 82.0, gw, 44.0, 700.0, TEXT, Align::Center);
    text(&mut ops, "RPM", gx, gy + 22.0 + 136.0, gw, 13.0, 500.0, DIM, Align::Center);
    text(&mut ops, "Spindle speed · limit 3000", gx, gy + gh - 34.0, gw, 13.0, 400.0, DIM, Align::Center);

    // tiles
    let temp = format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin());
    let pres = format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin());
    let out = format!("1 {}", 284 + sim.tick / 30);
    for (x, w, label, value, unit, tone) in [
        (326.0, 146.0, "Temperature", temp.as_str(), "°C", TEXT),
        (484.0, 146.0, "Pressure", pres.as_str(), "bar", TEXT),
        (642.0, 138.0, "Output", out.as_str(), "pcs", ACCENT),
    ] {
        panel(&mut ops, x, 64.0, w, 84.0, 14.0);
        text(&mut ops, label, x + 14.0, 78.0, w - 28.0, 12.0, 500.0, DIM, Align::Left);
        text(&mut ops, value, x + 14.0, 96.0, w - 28.0, 26.0, 600.0, tone, Align::Left);
        // unit after the value: an approximation of Slint's HorizontalLayout
        let vx = x + 14.0 + value.chars().count() as f64 * 15.5 + 5.0;
        text(&mut ops, unit, vx, 108.0, 40.0, 13.0, 400.0, DIM, Align::Left);
    }

    // chart
    let (cx, cy, cw, ch) = (326.0, 160.0, 454.0, 220.0);
    panel(&mut ops, cx, cy, cw, ch, 14.0);
    text(&mut ops, "Vibration, last 60 s", cx + 16.0, cy + 12.0, 200.0, 12.0, 500.0, DIM, Align::Left);
    text(&mut ops, "mm/s", cx + cw - 116.0, cy + 12.0, 100.0, 12.0, 400.0, DIM, Align::Right);
    for i in 0..3 {
        let y = cy + 62.0 + i as f64 * 48.0;
        ops.push(Op::FillRRect { rect: rr(cx + 16.0, y, cw - 32.0, 1.0, 0.0), color: LINE });
    }
    let (px, py, pw, ph) = (cx + 16.0, cy + 40.0, 422.0, 164.0);
    let mut line = BezPath::new();
    for (i, s) in sim.samples.iter().enumerate() {
        let p = Point::new(px + i as f64 * pw / 119.0, py + ph - *s as f64 * ph);
        if i == 0 { line.move_to(p) } else { line.line_to(p) }
    }
    let mut area = line.clone();
    area.line_to((px + pw, py + ph));
    area.line_to((px, py + ph));
    area.close_path();
    let a = Rgba(0x2f, 0xd6, 0xa3, 0x55);
    ops.push(Op::FillGradient { path: area, y0: py, y1: py + ph, c0: a, c1: Rgba(a.0, a.1, a.2, 0) });
    ops.push(Op::StrokePath { path: line, width: 2.0, color: ACCENT });

    // buttons
    for (i, (label, primary, tone)) in
        [("Pause", true, ACCENT), ("Recipe", false, ACCENT), ("Alarms", false, ACCENT), ("Stop", true, DANGER)]
            .into_iter()
            .enumerate()
    {
        let x = 20.0 + i as f64 * 193.0;
        if primary {
            ops.push(Op::FillRRect { rect: rr(x, 396.0, 181.0, 64.0, 12.0), color: tone });
        } else {
            panel(&mut ops, x, 396.0, 181.0, 64.0, 12.0);
        }
        let fg = if primary { Rgba(0x06, 0x23, 0x1a, 255) } else { TEXT };
        text(&mut ops, label, x, 396.0 + 22.0, 181.0, 15.0, 600.0, fg, Align::Center);
    }
    ops
}

/// Inset for an inside border of `width`.
pub fn inset(rect: &RoundedRect, width: f64) -> RoundedRect {
    let h = width / 2.0;
    let r = rect.rect();
    RoundedRect::from_rect(Rect::new(r.x0 + h, r.y0 + h, r.x1 - h, r.y1 - h), (rect.radii().top_left - h).max(0.0))
}
