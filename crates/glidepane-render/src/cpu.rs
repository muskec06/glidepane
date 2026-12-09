//! CPU renderer on vello_cpu (D-008). Redraws only the damaged regions:
//! each region is rasterized on its own and copied into the target.

use crate::text::{Fonts, GlyphRun};
use crate::{Pixmap, Renderer};
use glidepane_core::scene::{IRect, ImageData, NodeId, NodeKind, Paint, Scene, Walk};
use glidepane_core::{Color, kurbo};
use std::collections::HashMap;
use std::sync::Arc;
use vello_cpu::kurbo::{Affine, Cap, Join, Shape, Stroke};
use vello_cpu::peniko::{self, Gradient};
use vello_cpu::{Glyph, RasterizerSettings, RenderContext, RenderSettings, Resources};

type TextKey = (String, u64, u32, u32, u8);

pub struct CpuRenderer {
    fonts: Fonts,
    threads: u16,
    res: Resources,
    ctx: Option<RenderContext>,
    pixmap: Option<vello_cpu::Pixmap>,
    text_cache: HashMap<NodeId, (TextKey, Arc<Vec<GlyphRun>>)>,
    image_cache: HashMap<usize, vello_cpu::Image>,
}

fn col(c: Color) -> peniko::Color {
    peniko::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

fn paint(ctx: &mut RenderContext, p: &Paint) {
    match p {
        Paint::Solid(c) => ctx.set_paint(col(*c)),
        Paint::Linear { start, end, stops } => {
            let stops: Vec<(f32, peniko::Color)> = stops.iter().map(|(o, c)| (*o, col(*c))).collect();
            ctx.set_paint(Gradient::new_linear(*start, *end).with_stops(stops.as_slice()));
        }
    }
}

impl CpuRenderer {
    /// `threads`: extra rasterizer threads (0 = single-threaded).
    pub fn new(fonts: Fonts, threads: u16) -> Self {
        Self {
            fonts,
            threads,
            res: Resources::new(),
            ctx: None,
            pixmap: None,
            text_cache: HashMap::new(),
            image_cache: HashMap::new(),
        }
    }

    fn shaped(&mut self, id: NodeId, kind: &NodeKind) -> Arc<Vec<GlyphRun>> {
        let NodeKind::Text { text, width, size, weight, align, .. } = kind else { return Arc::default() };
        let key: TextKey = (text.clone(), width.to_bits(), size.to_bits(), weight.to_bits(), *align as u8);
        if let Some((k, runs)) = self.text_cache.get(&id)
            && *k == key
        {
            return runs.clone();
        }
        let runs = Arc::new(self.fonts.layout(text, *width, *size, *weight, *align));
        self.text_cache.insert(id, (key, runs.clone()));
        runs
    }

    fn image(&mut self, img: &ImageData) -> vello_cpu::Image {
        let key = Arc::as_ptr(&img.0) as usize;
        self.image_cache
            .entry(key)
            .or_insert_with(|| {
                let data = peniko::ImageData {
                    data: peniko::Blob::new(Arc::new(img.0.rgba.clone())),
                    format: peniko::ImageFormat::Rgba8,
                    alpha_type: peniko::ImageAlphaType::Alpha,
                    width: img.0.width,
                    height: img.0.height,
                };
                vello_cpu::Image {
                    image: vello_cpu::ImageSource::from_peniko_image_data(&data),
                    sampler: Default::default(),
                }
            })
            .clone()
    }

    fn draw_region(&mut self, scene: &Scene, r: IRect, target: &mut Pixmap) {
        // one scene-sized context; each region rasterizes into its own
        // pixmap at an offset, so only that region's pixels are produced
        let mut ctx = match self.ctx.take() {
            Some(c) if c.width() as u32 == scene.width && c.height() as u32 == scene.height => c,
            _ => RenderContext::new_with(
                scene.width as u16,
                scene.height as u16,
                RenderSettings { num_threads: self.threads, ..Default::default() },
            ),
        };
        ctx.reset();
        let base = Affine::IDENTITY;
        let region = r.to_rect();
        ctx.set_transform(base);
        ctx.set_paint(col(scene.background));
        ctx.fill_rect(&region);

        // collect first: drawing needs &mut self for caches
        let mut items: Vec<(NodeId, NodeKind, kurbo::Affine, Walk)> = Vec::new();
        scene.walk(|id, node, parent_t, w| {
            let visible_here = match node.kind {
                NodeKind::Group { .. } => true,
                _ => node.local_bounds().is_some_and(|b| parent_t.transform_rect_bbox(b).overlaps(region)),
            };
            if visible_here {
                items.push((id, node.kind.clone(), parent_t, w));
            }
        });
        for (id, kind, parent_t, w) in items {
            let t = base * parent_t;
            ctx.set_transform(t);
            match (&kind, w) {
                (NodeKind::Group { transform, clip, opacity }, Walk::Enter) => {
                    // every group pushes exactly one layer, popped on Leave
                    ctx.set_transform(t * *transform);
                    let clip_path = clip.map(|c| c.to_path(0.1));
                    let op = (*opacity < 1.0).then_some(*opacity);
                    ctx.push_layer(clip_path.as_ref(), None, op, None, None);
                }
                (NodeKind::Group { .. }, Walk::Leave) => ctx.pop_layer(),
                (NodeKind::Rect { rect, fill, border }, _) => {
                    if let Some(f) = fill {
                        paint(&mut ctx, f);
                        ctx.fill_path(&rect.to_path(0.1));
                    }
                    if let Some((w, c)) = border {
                        let h = w / 2.0;
                        let r0 = rect.rect();
                        let inner =
                            kurbo::RoundedRect::from_rect(r0.inflate(-h, -h), (rect.radii().top_left - h).max(0.0));
                        ctx.set_paint(col(*c));
                        ctx.set_stroke(Stroke::new(*w));
                        ctx.stroke_path(&inner.to_path(0.1));
                    }
                }
                (NodeKind::Path { path, fill, stroke }, _) => {
                    if let Some(f) = fill {
                        paint(&mut ctx, f);
                        ctx.fill_path(path);
                    }
                    if let Some(s) = stroke {
                        ctx.set_paint(col(s.color));
                        let st = Stroke::new(s.width);
                        ctx.set_stroke(if s.round { st.with_caps(Cap::Round).with_join(Join::Round) } else { st });
                        ctx.stroke_path(path);
                    }
                }
                (NodeKind::Text { origin, color, .. }, _) => {
                    let runs = self.shaped(id, &kind);
                    ctx.set_transform(t * Affine::translate(origin.to_vec2()));
                    ctx.set_paint(col(*color));
                    for run in runs.iter() {
                        let _ = ctx
                            .glyph_run(&mut self.res, &run.font)
                            .font_size(run.size)
                            .fill_glyphs(run.glyphs.iter().map(|&(id, x, y)| Glyph { id, x, y }));
                    }
                }
                (NodeKind::Image { rect, image }, _) => {
                    let brush = self.image(image);
                    let (iw, ih) = (image.0.width.max(1) as f64, image.0.height.max(1) as f64);
                    ctx.set_paint(brush);
                    ctx.set_paint_transform(
                        Affine::translate(rect.origin().to_vec2())
                            * Affine::scale_non_uniform(rect.width() / iw, rect.height() / ih),
                    );
                    ctx.fill_rect(rect);
                    ctx.reset_paint_transform();
                }
            }
        }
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
        // forget text of removed nodes now and then
        if self.text_cache.len() > 4096 {
            self.text_cache.clear();
        }
    }
}
