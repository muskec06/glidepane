//! Renderer trait, pixel buffers and snapshot testing.
//!
//! CPU renderer: vello_cpu (D-008). The GPU renderer (vello_gpu) follows.

use glidepane_core::scene::{IRect, Scene};

pub mod cpu;
#[cfg(feature = "gpu")]
pub mod gpu;
mod prep;
pub mod text;
pub use cpu::CpuRenderer;
pub use text::Fonts;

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

/// Draws a scene into a pixmap of the scene's size, but only inside
/// `regions` (the damage from [`Scene::take_damage`]; empty draws nothing;
/// `&[scene.full_rect()]` draws everything).
pub trait Renderer {
    fn name(&self) -> &'static str;
    fn render(&mut self, scene: &Scene, target: &mut Pixmap, regions: &[IRect]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_round_trip() {
        let mut pm = Pixmap::new(4, 3);
        for (i, b) in pm.data.iter_mut().enumerate() {
            *b = (i * 7) as u8;
        }
        let back = Pixmap::decode_png(&pm.encode_png().unwrap()).unwrap();
        assert_eq!(pm, back);
    }
}
