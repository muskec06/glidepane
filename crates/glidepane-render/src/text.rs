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

    /// Inter from `$GLIDEPANE_FONTS`, else `fonts/` next to the program (the
    /// release archives, phase-3/04), else /usr/share/fonts/opentype/inter.
    pub fn inter() -> Result<Self, String> {
        let beside = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("fonts")))
            .filter(|d| d.join(INTER[0]).is_file());
        let dir = match (std::env::var("GLIDEPANE_FONTS"), beside) {
            (Ok(d), _) => d,
            (Err(_), Some(d)) => d.to_string_lossy().into_owned(),
            _ => "/usr/share/fonts/opentype/inter".into(),
        };
        let paths: Vec<_> = INTER.iter().map(|f| std::path::Path::new(&dir).join(f)).collect();
        Self::from_files(&paths, "Inter").map_err(|e| {
            format!("font Inter not found: {e} (install fonts-inter, put the Inter files in fonts/ next to the program, or set GLIDEPANE_FONTS)")
        })
    }

    fn build(&mut self, s: &str, size: f32, weight: f32) -> parley::Layout<()> {
        let mut b = self.layout_cx.ranged_builder(&mut self.font_cx, s, 1.0, true);
        b.push_default(StyleProperty::FontFamily(parley::FontFamily::named(&self.family)));
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
        // a word wider than the box breaks instead of running out of it
        b.push_default(StyleProperty::OverflowWrap(parley::OverflowWrap::BreakWord));
        b.build(s)
    }

    /// Size of a text: (width of the widest line, height, lines). With
    /// `max_width` it wraps; with `max_lines` the height stops after that many lines.
    pub fn measure(
        &mut self,
        s: &str,
        max_width: Option<f32>,
        size: f32,
        weight: f32,
        max_lines: Option<u32>,
    ) -> (f32, f32, usize) {
        let mut layout = self.build(s, size, weight);
        layout.break_all_lines(max_width);
        let n = layout.len();
        let keep = max_lines.map_or(n, |m| (m as usize).min(n));
        let height: f32 = layout.lines().take(keep).map(|l| l.metrics().line_height).sum();
        let width = layout.lines().take(keep).map(|l| l.metrics().advance).fold(0.0f32, f32::max);
        (width.ceil(), height.ceil(), n)
    }

    /// Width of a text on one line, trailing spaces included, not rounded.
    pub fn advance(&mut self, s: &str, size: f32, weight: f32) -> f32 {
        let mut layout = self.build(s, size, weight);
        layout.break_all_lines(None);
        layout.lines().map(|l| l.metrics().advance).fold(0.0f32, f32::max)
    }

    /// The text cut so that it fits in `max_lines` lines of `width`, ending
    /// with an ellipsis when something was cut.
    pub fn fit(&mut self, s: &str, width: f32, size: f32, weight: f32, max_lines: u32) -> String {
        let fits = |f: &mut Self, t: &str| f.measure(t, Some(width), size, weight, None).2 <= max_lines as usize;
        if fits(self, s) {
            return s.to_string();
        }
        let chars: Vec<char> = s.chars().collect();
        let (mut lo, mut hi) = (0usize, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let cand: String = chars[..mid].iter().collect::<String>().trim_end().to_string() + "…";
            if fits(self, &cand) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        chars[..lo].iter().collect::<String>().trim_end().to_string() + "…"
    }

    /// Caret stops of a text on one line: `(char index, x)` at every edge of
    /// a grapheme cluster, sorted by index, from `(0, 0)` to
    /// `(char count, width)`. One shaping, so hit-testing a long text is linear.
    pub fn carets(&mut self, s: &str, size: f32, weight: f32) -> Vec<(usize, f32)> {
        let mut layout = self.build(s, size, weight);
        layout.break_all_lines(None);
        let mut char_at = vec![0usize; s.len() + 1];
        let mut n = 0;
        for (b, _) in s.char_indices() {
            char_at[b] = n;
            n += 1;
        }
        char_at[s.len()] = n;
        let mut out = vec![(0usize, 0.0f32), (n, 0.0)];
        let mut width = 0.0f32;
        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(gr) = item else { continue };
                let mut x = gr.offset();
                for c in gr.run().visual_clusters() {
                    let r = c.text_range();
                    let (start, end) = if c.is_rtl() { (x + c.advance(), x) } else { (x, x + c.advance()) };
                    out.push((char_at[r.start.min(s.len())], start));
                    out.push((char_at[r.end.min(s.len())], end));
                    x += c.advance();
                }
                width = width.max(x);
            }
        }
        out[1].1 = width;
        out.sort_by_key(|p| p.0);
        out.dedup_by_key(|p| p.0);
        out
    }

    pub fn layout(&mut self, s: &str, width: f64, size: f32, weight: f32, align: Align) -> Vec<GlyphRun> {
        let mut layout = self.build(s, size, weight);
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
