//! Drawing the display list with the Vello API shared by vello_cpu and
//! vello_gpu (both build on vello_common). One macro, two contexts.

macro_rules! vello_draw {
    ($ctx:expr, $ops:expr, $glyphs:expr, $vc:path) => {{
        use vc::kurbo::{Cap, Join, Rect, Shape, Stroke};
        use vc::peniko::{Color, Gradient};
        use $crate::dash::{self, Op, Rgba};
        use $vc as vc;
        let col = |c: Rgba| Color::from_rgba8(c.0, c.1, c.2, c.3);
        let ctx = $ctx;
        ctx.set_paint(col(dash::BG));
        ctx.fill_rect(&Rect::new(0.0, 0.0, dash::W as f64, dash::H as f64));
        for op in $ops {
            match op {
                Op::FillRRect { rect, color } => {
                    ctx.set_paint(col(*color));
                    ctx.fill_path(&rect.to_path(0.1));
                }
                Op::StrokeRRect { rect, width, color } => {
                    ctx.set_paint(col(*color));
                    ctx.set_stroke(Stroke::new(*width));
                    ctx.stroke_path(&dash::inset(rect, *width).to_path(0.1));
                }
                Op::StrokePath { path, width, color } => {
                    ctx.set_paint(col(*color));
                    ctx.set_stroke(Stroke::new(*width).with_caps(Cap::Round).with_join(Join::Round));
                    ctx.stroke_path(path);
                }
                Op::FillGradient { path, y0, y1, c0, c1 } => {
                    let g = Gradient::new_linear((0.0, *y0), (0.0, *y1)).with_stops([col(*c0), col(*c1)]);
                    ctx.set_paint(g);
                    ctx.fill_path(path);
                }
                Op::Glyphs { runs, color } => {
                    ctx.set_paint(col(*color));
                    for run in runs {
                        $glyphs(&mut *ctx, run);
                    }
                }
                Op::Text { .. } => panic!("shape() the display list first"),
            }
        }
    }};
}
pub(crate) use vello_draw;
