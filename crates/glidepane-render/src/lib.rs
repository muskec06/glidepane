//! Renderer trait, pixel buffers and snapshot testing.
//!
//! Real renderers (CPU and GPU) are chosen by measurement in phase-0/03; this
//! crate only defines what they implement and how their output is checked.

use glidepane_core::{Color, Node, Scene};

pub mod snapshot;

/// Straight RGBA8 image, row-major, no padding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixmap {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Pixmap {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0; width as usize * height as usize * 4] }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }

    pub fn encode_png(&self) -> Result<Vec<u8>, png::EncodingError> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&self.data)?;
        Ok(out)
    }

    /// Decodes an 8-bit RGB or RGBA PNG.
    pub fn decode_png(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().map_err(|e| e.to_string())?;
        let size = reader.output_buffer_size().ok_or("image too large")?;
        let mut buf = vec![0; size];
        let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
        if info.bit_depth != png::BitDepth::Eight {
            return Err(format!("unsupported bit depth {:?}", info.bit_depth));
        }
        let data = match info.color_type {
            png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
            png::ColorType::Rgb => buf[..info.buffer_size()].chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
            other => return Err(format!("unsupported colour type {other:?}")),
        };
        Ok(Self { width: info.width, height: info.height, data })
    }
}

/// Draws a scene into a pixmap of the scene's size.
pub trait Renderer {
    fn name(&self) -> &'static str;
    fn render(&mut self, scene: &Scene) -> Pixmap;
}

/// Reference renderer for the test harness: pixel-aligned rectangles only,
/// source-over blending, no anti-aliasing. Not a production renderer.
#[derive(Default)]
pub struct ReferenceRenderer;

impl Renderer for ReferenceRenderer {
    fn name(&self) -> &'static str {
        "reference"
    }

    fn render(&mut self, scene: &Scene) -> Pixmap {
        let mut pm = Pixmap::new(scene.width, scene.height);
        let bg = scene.background;
        for px in pm.data.chunks_mut(4) {
            px.copy_from_slice(&[bg.r, bg.g, bg.b, bg.a]);
        }
        for node in &scene.nodes {
            match node {
                Node::FillRect { rect, color } => {
                    let clamp = |v: f32, max: u32| (v.round().max(0.0) as u32).min(max);
                    let (x0, x1) = (clamp(rect.x, pm.width), clamp(rect.x + rect.w, pm.width));
                    let (y0, y1) = (clamp(rect.y, pm.height), clamp(rect.y + rect.h, pm.height));
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let i = (y as usize * pm.width as usize + x as usize) * 4;
                            blend(&mut pm.data[i..i + 4], *color);
                        }
                    }
                }
            }
        }
        pm
    }
}

fn blend(dst: &mut [u8], src: Color) {
    let sa = src.a as u32;
    let da = dst[3] as u32;
    let out_a = sa * 255 + da * (255 - sa);
    if out_a == 0 {
        dst.copy_from_slice(&[0, 0, 0, 0]);
        return;
    }
    for (d, s) in dst[..3].iter_mut().zip([src.r, src.g, src.b]) {
        let v = (s as u32 * sa * 255 + *d as u32 * da * (255 - sa)) / out_a;
        *d = v as u8;
    }
    dst[3] = ((out_a + 127) / 255) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;
    use glidepane_core::Rect;

    #[test]
    fn png_round_trip() {
        let mut s = Scene::new(4, 3, Color::rgb(10, 20, 30));
        s.fill_rect(Rect::new(1.0, 1.0, 2.0, 1.0), Color::rgba(200, 0, 0, 128));
        let pm = ReferenceRenderer.render(&s);
        let back = Pixmap::decode_png(&pm.encode_png().unwrap()).unwrap();
        assert_eq!(pm, back);
    }

    #[test]
    fn half_transparent_red_over_black() {
        let mut s = Scene::new(1, 1, Color::rgb(0, 0, 0));
        s.fill_rect(Rect::new(0.0, 0.0, 1.0, 1.0), Color::rgba(255, 0, 0, 128));
        assert_eq!(ReferenceRenderer.render(&s).pixel(0, 0), [128, 0, 0, 255]);
    }
}
