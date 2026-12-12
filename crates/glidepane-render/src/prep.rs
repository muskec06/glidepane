//! Turns a scene region into a flat command list that both renderers
//! replay with the same Vello API (vello_cpu and vello_gpu share
//! vello_common's types), so CPU and GPU draw the same thing.

use crate::text::{Fonts, GlyphRun};
use glidepane_core::Color;
use glidepane_core::kurbo::{self, Affine, BezPath, Rect, Shape};
use glidepane_core::scene::{ImageData, NodeId, NodeKind, Paint, Scene, Walk};
use std::collections::HashMap;
use std::sync::Arc;
use vello_cpu::PaintType;
use vello_cpu::kurbo::{Cap, Join, Stroke};
use vello_cpu::peniko::{self, Gradient};

pub(crate) enum Cmd {
    Push {
        t: Affine,
        clip: Option<BezPath>,
        opacity: Option<f32>,
        /// Gaussian blur, standard deviation in px.
        blur: Option<f32>,
    },
    Pop,
    Shadow {
        t: Affine,
        rect: Rect,
        radius: f32,
        blur: f32,
        color: peniko::Color,
    },
    Fill {
        t: Affine,
        path: BezPath,
        paint: PaintType,
    },
    /// `image`: the source of an image paint (the GPU renderer uploads it).
    FillRect {
        t: Affine,
        rect: Rect,
        paint: PaintType,
        paint_t: Affine,
        #[cfg_attr(not(feature = "gpu"), allow(dead_code))]
        image: Option<ImageData>,
    },
    Stroke {
        t: Affine,
        path: BezPath,
        stroke: Stroke,
        color: peniko::Color,
    },
    Glyphs {
        t: Affine,
        runs: Arc<Vec<GlyphRun>>,
        color: peniko::Color,
    },
}

pub(crate) fn col(c: Color) -> peniko::Color {
    peniko::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

fn paint(p: &Paint) -> PaintType {
    match p {
        Paint::Solid(c) => col(*c).into(),
        Paint::Linear { start, end, stops } => {
            let stops: Vec<(f32, peniko::Color)> = stops.iter().map(|(o, c)| (*o, col(*c))).collect();
            Gradient::new_linear(*start, *end).with_stops(stops.as_slice()).into()
        }
    }
}

type TextKey = (String, u64, u32, u32, u8);

pub(crate) struct Prep {
    pub fonts: Fonts,
    text_cache: HashMap<NodeId, (TextKey, Arc<Vec<GlyphRun>>)>,
    /// Decoded images by address; the entry keeps the image alive so the
    /// address is not reused, and goes once only the cache holds it.
    image_cache: HashMap<usize, (ImageData, vello_cpu::Image)>,
}

impl Prep {
    pub fn new(fonts: Fonts) -> Self {
        Self { fonts, text_cache: HashMap::new(), image_cache: HashMap::new() }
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
        if self.text_cache.len() > 4096 {
            self.text_cache.clear();
        }
        self.text_cache.insert(id, (key, runs.clone()));
        runs
    }

    fn image(&mut self, img: &ImageData) -> vello_cpu::Image {
        let key = Arc::as_ptr(&img.0) as usize;
        self.image_cache
            .entry(key)
            .or_insert_with(|| {
                let keep = img.clone();
                let data = peniko::ImageData {
                    data: peniko::Blob::new(Arc::new(img.0.rgba.clone())),
                    format: peniko::ImageFormat::Rgba8,
                    alpha_type: peniko::ImageAlphaType::Alpha,
                    width: img.0.width,
                    height: img.0.height,
                };
                let image = vello_cpu::Image {
                    image: vello_cpu::ImageSource::from_peniko_image_data(&data),
                    sampler: Default::default(),
                };
                (keep, image)
            })
            .1
            .clone()
    }

    /// Drops cached images the scene no longer holds (an app image replaced
    /// by a newer frame).
    pub fn evict_images(&mut self) {
        self.image_cache.retain(|_, (img, _)| Arc::strong_count(&img.0) > 1);
    }

    /// Commands for everything that may touch `region` (scene coordinates),
    /// starting with the background.
    pub fn commands(&mut self, scene: &Scene, region: Rect) -> Vec<Cmd> {
        let mut nodes: Vec<(NodeId, NodeKind, Affine, Walk)> = Vec::new();
        // A blurred group spreads its children's pixels: inside one, a child
        // near the region (within 3 sigma, in scene units) still counts.
        let mut spread: Vec<f64> = vec![0.0];
        scene.walk(|id, node, parent_t, w| {
            let keep = match (&node.kind, w) {
                (NodeKind::Group { transform, blur, .. }, Walk::Enter) => {
                    let c = (parent_t * *transform).as_coeffs();
                    let outer = *spread.last().unwrap_or(&0.0);
                    spread.push(outer + 3.0 * blur.max(0.0) as f64 * c[0].hypot(c[1]));
                    true
                }
                (NodeKind::Group { .. }, Walk::Leave) => {
                    spread.pop();
                    true
                }
                _ => {
                    let m = *spread.last().unwrap_or(&0.0);
                    node.local_bounds().is_some_and(|b| parent_t.transform_rect_bbox(b).overlaps(region.inflate(m, m)))
                }
            };
            if keep {
                nodes.push((id, node.kind.clone(), parent_t, w));
            }
        });
        let mut out = vec![Cmd::FillRect {
            t: Affine::IDENTITY,
            rect: region,
            paint: col(scene.background).into(),
            paint_t: Affine::IDENTITY,
            image: None,
        }];
        for (id, kind, t, w) in nodes {
            match (&kind, w) {
                (NodeKind::Group { transform, clip, opacity, blur }, Walk::Enter) => out.push(Cmd::Push {
                    t: t * *transform,
                    clip: clip.map(|c| c.to_path(0.1)),
                    opacity: (*opacity < 1.0).then_some(*opacity),
                    blur: (*blur > 0.0).then_some(*blur),
                }),
                (NodeKind::Shadow { rect, blur, color }, _) => out.push(Cmd::Shadow {
                    t,
                    rect: rect.rect(),
                    radius: rect.radii().top_left as f32,
                    blur: *blur as f32,
                    color: col(*color),
                }),
                (NodeKind::Group { .. }, Walk::Leave) => out.push(Cmd::Pop),
                (NodeKind::Rect { rect, fill, border }, _) => {
                    if let Some(f) = fill {
                        out.push(Cmd::Fill { t, path: rect.to_path(0.1), paint: paint(f) });
                    }
                    if let Some((w, c)) = border {
                        let h = w / 2.0;
                        let inner = kurbo::RoundedRect::from_rect(
                            rect.rect().inflate(-h, -h),
                            (rect.radii().top_left - h).max(0.0),
                        );
                        out.push(Cmd::Stroke { t, path: inner.to_path(0.1), stroke: Stroke::new(*w), color: col(*c) });
                    }
                }
                (NodeKind::Path { path, fill, stroke }, _) => {
                    if let Some(f) = fill {
                        out.push(Cmd::Fill { t, path: path.clone(), paint: paint(f) });
                    }
                    if let Some(s) = stroke {
                        let st = Stroke::new(s.width);
                        let st = if s.round { st.with_caps(Cap::Round).with_join(Join::Round) } else { st };
                        out.push(Cmd::Stroke { t, path: path.clone(), stroke: st, color: col(s.color) });
                    }
                }
                (NodeKind::Text { origin, color, .. }, _) => {
                    let runs = self.shaped(id, &kind);
                    out.push(Cmd::Glyphs { t: t * Affine::translate(origin.to_vec2()), runs, color: col(*color) });
                }
                (NodeKind::Image { rect, image }, _) => {
                    let brush = self.image(image);
                    let (iw, ih) = (image.0.width.max(1) as f64, image.0.height.max(1) as f64);
                    let paint_t = Affine::translate(rect.origin().to_vec2())
                        * Affine::scale_non_uniform(rect.width() / iw, rect.height() / ih);
                    out.push(Cmd::FillRect {
                        t,
                        rect: *rect,
                        paint: brush.into(),
                        paint_t,
                        image: Some(image.clone()),
                    });
                }
            }
        }
        out
    }
}

/// Replays commands on a vello_cpu `RenderContext` or a vello_gpu `Scene`.
macro_rules! replay {
    ($ctx:expr, $res:expr, $cmds:expr) => {{
        use $crate::prep::Cmd;
        let ctx = $ctx;
        for cmd in $cmds {
            match cmd {
                Cmd::Push { t, clip, opacity, blur } => {
                    use vello_cpu::filter_effects::{EdgeMode, Filter, FilterPrimitive};
                    ctx.set_transform(t);
                    let filter =
                        blur.map(|s| Filter::from_primitive(FilterPrimitive::gaussian_blur(s, EdgeMode::None)));
                    ctx.push_layer(clip.as_ref(), None, opacity, None, filter);
                }
                Cmd::Pop => ctx.pop_layer(),
                Cmd::Shadow { t, rect, radius, blur, color } => {
                    ctx.set_transform(t);
                    ctx.set_paint(color);
                    ctx.fill_blurred_rounded_rect(&rect, radius, blur);
                }
                Cmd::Fill { t, path, paint } => {
                    ctx.set_transform(t);
                    ctx.set_paint(paint);
                    ctx.fill_path(&path);
                }
                Cmd::FillRect { t, rect, paint, paint_t, .. } => {
                    ctx.set_transform(t);
                    ctx.set_paint(paint);
                    ctx.set_paint_transform(paint_t);
                    ctx.fill_rect(&rect);
                    ctx.reset_paint_transform();
                }
                Cmd::Stroke { t, path, stroke, color } => {
                    ctx.set_transform(t);
                    ctx.set_paint(color);
                    ctx.set_stroke(stroke);
                    ctx.stroke_path(&path);
                }
                Cmd::Glyphs { t, runs, color } => {
                    ctx.set_transform(t);
                    ctx.set_paint(color);
                    for run in runs.iter() {
                        let _ = ctx
                            .glyph_run($res, &run.font)
                            .font_size(run.size)
                            .fill_glyphs(run.glyphs.iter().map(|&(id, x, y)| vello_cpu::Glyph { id, x, y }));
                    }
                }
            }
        }
    }};
}
pub(crate) use replay;

#[cfg(test)]
mod tests {
    use super::*;

    /// Commands for a region 8 px right of a rect inside a group blurred by `blur`.
    fn near_blurred(blur: f32) -> usize {
        let mut scene = Scene::new(200, 100, Color::rgb(0, 0, 0));
        let g = scene.add(Scene::ROOT, NodeKind::Group { transform: Affine::IDENTITY, clip: None, opacity: 1.0, blur });
        let rect = kurbo::RoundedRect::new(0.0, 0.0, 20.0, 20.0, 0.0);
        scene.add(g, NodeKind::Rect { rect, fill: Some(Color::rgb(255, 255, 255).into()), border: None });
        let mut prep = Prep::new(Fonts::inter().unwrap());
        prep.commands(&scene, Rect::new(29.0, 0.0, 40.0, 10.0)).len()
    }

    #[test]
    fn a_blurred_group_keeps_children_whose_halo_reaches_the_region() {
        assert_eq!(near_blurred(0.0), 5, "background, push and pop of root and group: the rect is culled");
        assert_eq!(near_blurred(4.0), 6, "the rect's blur (3 x 4 px) reaches the region");
    }
}
