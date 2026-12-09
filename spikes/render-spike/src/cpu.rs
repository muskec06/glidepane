//! CPU candidate: vello_cpu.

use crate::dash::{H, Op, W};
use crate::text::GlyphRun;
use crate::vello_common_draw::vello_draw;
use vello_cpu::{Glyph, Pixmap, RenderContext, RenderMode, RenderSettings, Resources};

pub struct Cpu {
    ctx: RenderContext,
    res: Resources,
    pix: Pixmap,
}

impl Cpu {
    pub fn new(threads: u16) -> Self {
        let settings = RenderSettings { num_threads: threads, ..Default::default() };
        let _ = RenderMode::OptimizeSpeed;
        Self {
            ctx: RenderContext::new_with(W as u16, H as u16, settings),
            res: Resources::new(),
            pix: Pixmap::new(W as u16, H as u16),
        }
    }

    pub fn render(&mut self, ops: &[Op]) {
        self.ctx.reset();
        let res = &mut self.res;
        let mut glyphs = |ctx: &mut RenderContext, run: &GlyphRun| {
            let _ = ctx
                .glyph_run(res, &run.data)
                .font_size(run.size)
                .fill_glyphs(run.glyphs.iter().map(|&(id, x, y)| Glyph { id, x, y }));
        };
        vello_draw!(&mut self.ctx, ops, glyphs, vello_cpu);
        self.ctx.flush();
        self.ctx.render(&mut self.pix, &mut self.res);
    }

    /// Straight RGBA8.
    pub fn rgba(&self) -> Vec<u8> {
        // The background is opaque, so premultiplied equals straight alpha.
        self.pix.data_as_u8_slice().to_vec()
    }
}
