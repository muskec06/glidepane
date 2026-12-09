//! Text layout shared by all renderers: parley shapes and positions glyphs,
//! each renderer only draws positioned glyphs. Fonts: the Inter OTF files.

use crate::dash::Align;
use parley::{
    Alignment, AlignmentOptions, FontContext, FontWeight, LayoutContext, PositionedLayoutItem, StyleProperty,
    fontique::Blob,
};
use std::sync::Arc;

pub struct Fonts {
    pub files: Vec<Arc<Vec<u8>>>,
    font_cx: FontContext,
    layout_cx: LayoutContext<()>,
}

/// One run of glyphs in one font, in pixel coordinates (baseline positions).
#[derive(Clone, Debug)]
pub struct GlyphRun {
    /// Index into `Fonts::files`.
    pub font: usize,
    pub size: f32,
    pub glyphs: Vec<(u32, f32, f32)>,
    #[cfg_attr(not(any(feature = "cpu", feature = "vello-gpu")), allow(dead_code))]
    pub data: parley::FontData,
}

pub const FONT_FILES: [&str; 4] = ["Inter-Regular.otf", "Inter-Medium.otf", "Inter-SemiBold.otf", "Inter-Bold.otf"];

impl Fonts {
    /// Loads the Inter files from `dir`; nothing else is read.
    pub fn load(dir: &str) -> Result<Self, String> {
        let mut font_cx = FontContext::new();
        let mut files = Vec::new();
        for name in FONT_FILES {
            let path = std::path::Path::new(dir).join(name);
            let bytes = Arc::new(std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?);
            font_cx.collection.register_fonts(Blob::new(bytes.clone()), None);
            files.push(bytes);
        }
        Ok(Self { files, font_cx, layout_cx: LayoutContext::new() })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn layout(&mut self, s: &str, x: f64, y: f64, w: f64, size: f32, weight: f32, align: Align) -> Vec<GlyphRun> {
        let mut b = self.layout_cx.ranged_builder(&mut self.font_cx, s, 1.0, true);
        b.push_default(StyleProperty::FontFamily(parley::FontFamily::named("Inter")));
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
        let mut layout = b.build(s);
        let al = match align {
            Align::Left => Alignment::Start,
            Align::Center => Alignment::Center,
            Align::Right => Alignment::End,
        };
        layout.set_alignment(al, AlignmentOptions::default());
        layout.break_all_lines(Some(w as f32));
        let mut out = Vec::new();
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let run = gr.run();
                    let font = run.font();
                    let idx = self.files.iter().position(|f| f.as_ptr() == font.data.data().as_ptr()).unwrap_or(0);
                    out.push(GlyphRun {
                        font: idx,
                        size: run.font_size(),
                        glyphs: gr.positioned_glyphs().map(|g| (g.id, g.x + x as f32, g.y + y as f32)).collect(),
                        data: font.clone(),
                    });
                }
            }
        }
        out
    }
}
