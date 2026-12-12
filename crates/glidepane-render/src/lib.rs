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

    /// Decodes a PNG (any colour type and depth) or a JPEG (baseline or
    /// progressive) into RGBA8; refuses more than `max_pixels` before
    /// allocating (phase-4/01i). The bytes are untrusted.
    pub fn decode_image(bytes: &[u8], max_pixels: u64) -> Result<Self, String> {
        let check = |w: u64, h: u64| {
            if w == 0 || h == 0 {
                Err("empty image".to_string())
            } else if w * h > max_pixels {
                Err(format!("{w} x {h} is over {:.0} megapixels", max_pixels as f64 / 1e6))
            } else {
                Ok(())
            }
        };
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            // the size from IHDR first: the decoder's own limits differ by platform
            if bytes.len() >= 24 && &bytes[12..16] == b"IHDR" {
                let be = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) as u64;
                check(be(16), be(20))?;
            }
            let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
            dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
            let mut reader = dec.read_info().map_err(|e| e.to_string())?;
            let (w, h) = (reader.info().width, reader.info().height);
            check(w as u64, h as u64)?;
            let size = reader.output_buffer_size().ok_or("image too large")?;
            let mut buf = vec![0; size];
            let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
            let buf = &buf[..info.buffer_size()];
            let data = match info.color_type {
                png::ColorType::Rgba => buf.to_vec(),
                png::ColorType::Rgb => buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
                png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
                png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
                other => return Err(format!("unsupported colour type {other:?}")),
            };
            return Ok(Self { width: w, height: h, data });
        }
        if bytes.starts_with(&[0xff, 0xd8]) {
            use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
            let opts = DecoderOptions::default()
                .jpeg_set_out_colorspace(ColorSpace::RGBA)
                .set_max_width(16384)
                .set_max_height(16384);
            let mut dec = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), opts);
            dec.decode_headers().map_err(|e| format!("JPEG: {e:?}"))?;
            let info = dec.info().ok_or("JPEG: no header")?;
            check(info.width as u64, info.height as u64)?;
            let data = dec.decode().map_err(|e| format!("JPEG: {e:?}"))?;
            let (w, h) = (info.width as u32, info.height as u32);
            if data.len() != w as usize * h as usize * 4 {
                return Err("JPEG: unexpected output size".into());
            }
            return Ok(Self { width: w, height: h, data });
        }
        Err("not a PNG or JPEG file".into())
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
