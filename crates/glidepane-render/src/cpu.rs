//! CPU renderer on vello_cpu (D-008). Redraws only the damaged regions:
//! one scene-sized context, each region rasterized at an offset into its
//! own pixmap and copied into the target.

use crate::prep::{Prep, replay};
use crate::text::Fonts;
use crate::{Pixmap, Renderer};
use glidepane_core::scene::{IRect, Scene};
use vello_cpu::{RasterizerSettings, RenderContext, RenderSettings, Resources};

pub struct CpuRenderer {
    prep: Prep,
    threads: u16,
    res: Resources,
    ctx: Option<RenderContext>,
    pixmap: Option<vello_cpu::Pixmap>,
}

impl CpuRenderer {
    /// `threads`: extra rasterizer threads (0 = single-threaded).
    pub fn new(fonts: Fonts, threads: u16) -> Self {
        Self { prep: Prep::new(fonts), threads, res: Resources::new(), ctx: None, pixmap: None }
    }

    fn draw_region(&mut self, scene: &Scene, r: IRect, target: &mut Pixmap) {
        let mut ctx = match self.ctx.take() {
            Some(c) if c.width() as u32 == scene.width && c.height() as u32 == scene.height => c,
            _ => RenderContext::new_with(
                scene.width as u16,
                scene.height as u16,
                RenderSettings { num_threads: self.threads, ..Default::default() },
            ),
        };
        ctx.reset();
        let cmds = self.prep.commands(scene, r.to_rect());
        let res = &mut self.res;
        replay!(&mut ctx, res, cmds);
        ctx.flush();
        let mut pm = match self.pixmap.take() {
            Some(p) if p.width() as u32 == r.w && p.height() as u32 == r.h => p,
            _ => vello_cpu::Pixmap::new(r.w as u16, r.h as u16),
        };
        let settings = RasterizerSettings { offset: (-(r.x as i32), -(r.y as i32)), ..Default::default() };
        ctx.render_with(&mut pm, &mut self.res, settings);
        // opaque background: premultiplied == straight
        let src = pm.data_as_u8_slice();
        let row = r.w as usize * 4;
        for y in 0..r.h as usize {
            let d = ((r.y as usize + y) * target.width as usize + r.x as usize) * 4;
            target.data[d..d + row].copy_from_slice(&src[y * row..(y + 1) * row]);
        }
        self.ctx = Some(ctx);
        self.pixmap = Some(pm);
    }
}

impl Renderer for CpuRenderer {
    fn name(&self) -> &'static str {
        "vello_cpu"
    }

    fn render(&mut self, scene: &Scene, target: &mut Pixmap, regions: &[IRect]) {
        if (target.width, target.height) != (scene.width, scene.height) {
            *target = Pixmap::new(scene.width, scene.height);
        }
        for r in regions {
            let r = IRect {
                w: r.w.min(scene.width.saturating_sub(r.x)),
                h: r.h.min(scene.height.saturating_sub(r.y)),
                ..*r
            };
            if r.w > 0 && r.h > 0 {
                self.draw_region(scene, r, target);
            }
        }
        self.prep.evict_images();
    }
}
