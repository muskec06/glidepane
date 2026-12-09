//! Text shaping with parley. Fonts are loaded only from files the caller
//! names (UI files are untrusted; nothing else is read).

use glidepane_core::scene::Align;
use parley::{
    Alignment, AlignmentOptions, FontContext, FontWeight, LayoutContext, PositionedLayoutItem, StyleProperty,
    fontique::Blob,
};
use std::sync::Arc;

pub struct Fonts {
    font_cx: FontContext,
    layout_cx: LayoutContext<()>,
    family: String,
}

/// One run of glyphs in one font: (glyph id, x, y) with y on the baseline,
/// relative to the text box's top-left.
#[derive(Clone, Debug)]
pub struct GlyphRun {
    pub font: parley::FontData,
    pub size: f32,
    pub glyphs: Vec<(u32, f32, f32)>,
}

/// The Inter files used by tests and examples (Debian/Ubuntu `fonts-inter`).
pub const INTER: [&str; 4] = ["Inter-Regular.otf", "Inter-Medium.otf", "Inter-SemiBold.otf", "Inter-Bold.otf"];

impl Fonts {
    /// Loads the given font files; `family` is the family name to use.
    pub fn from_files(paths: &[std::path::PathBuf], family: &str) -> Result<Self, String> {
        let mut font_cx = FontContext::new();
        for path in paths {
            let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            font_cx.collection.register_fonts(Blob::new(Arc::new(bytes)), None);
        }
        Ok(Self { font_cx, layout_cx: LayoutContext::new(), family: family.into() })
    }

    /// Inter from `$GLIDEPANE_FONTS` or /usr/share/fonts/opentype/inter.
    pub fn inter() -> Result<Self, String> {
        let dir = std::env::var("GLIDEPANE_FONTS").unwrap_or_else(|_| "/usr/share/fonts/opentype/inter".into());
        let paths: Vec<_> = INTER.iter().map(|f| std::path::Path::new(&dir).join(f)).collect();
        Self::from_files(&paths, "Inter").map_err(|e| format!("{e} (apt install fonts-inter, or set GLIDEPANE_FONTS)"))
    }

    pub fn layout(&mut self, s: &str, width: f64, size: f32, weight: f32, align: Align) -> Vec<GlyphRun> {
        let mut b = self.layout_cx.ranged_builder(&mut self.font_cx, s, 1.0, true);
        b.push_default(StyleProperty::FontFamily(parley::FontFamily::named(&self.family)));
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
        let mut layout = b.build(s);
        let al = match align {
            Align::Start => Alignment::Start,
            Align::Center => Alignment::Center,
            Align::End => Alignment::End,
        };
        layout.set_alignment(al, AlignmentOptions::default());
        layout.break_all_lines(Some(width as f32));
        let mut out = Vec::new();
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let run = gr.run();
                    out.push(GlyphRun {
                        font: run.font().clone(),
                        size: run.font_size(),
                        glyphs: gr.positioned_glyphs().map(|g| (g.id, g.x, g.y)).collect(),
                    });
                }
            }
        }
        out
    }
}
