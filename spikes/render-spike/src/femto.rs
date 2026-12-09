//! GPU candidate: femtovg on OpenGL (ES), headless through an EGL device and
//! a surfaceless context; draws into an offscreen image, glFinish per frame.

use crate::dash::{self, H, Op, Rgba, W};
use femtovg::{
    Canvas, Color, FontId, ImageFlags, LineCap, LineJoin, Paint, Path, PixelFormat, PositionedGlyph, RenderTarget,
    renderer::OpenGl,
};
use glow::HasContext;
use glutin::api::egl::{context::PossiblyCurrentContext, device::Device, display::Display};
use glutin::config::{ConfigSurfaceTypes, ConfigTemplateBuilder};
use glutin::context::{ContextApi, ContextAttributesBuilder, Version};
use glutin::display::GlDisplay;
use kurbo::{BezPath, PathEl, Shape};

pub struct Femto {
    canvas: Canvas<OpenGl>,
    gl: glow::Context,
    fonts: Vec<FontId>,
    _ctx: PossiblyCurrentContext,
    pub api: String,
}

fn col(c: Rgba) -> Color {
    Color::rgba(c.0, c.1, c.2, c.3)
}

fn path(p: &BezPath) -> Path {
    let mut out = Path::new();
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(a) => out.move_to(a.x as f32, a.y as f32),
            PathEl::LineTo(a) => out.line_to(a.x as f32, a.y as f32),
            PathEl::QuadTo(a, b) => out.quad_to(a.x as f32, a.y as f32, b.x as f32, b.y as f32),
            PathEl::CurveTo(a, b, c) => {
                out.bezier_to(a.x as f32, a.y as f32, b.x as f32, b.y as f32, c.x as f32, c.y as f32)
            }
            PathEl::ClosePath => out.close(),
        }
    }
    out
}

impl Femto {
    /// `api`: "gles2", "gles3" or "gl".
    pub fn new(api: &str, font_files: &[std::sync::Arc<Vec<u8>>]) -> Result<Self, String> {
        let ctx_api = match api {
            "gles2" => ContextApi::Gles(Some(Version::new(2, 0))),
            "gles3" => ContextApi::Gles(Some(Version::new(3, 0))),
            "gl" => ContextApi::OpenGl(Some(Version::new(3, 3))),
            other => return Err(format!("unknown GL api {other:?} (gles2|gles3|gl)")),
        };
        let device = Device::query_devices().map_err(|e| e.to_string())?.next().ok_or("no EGL device")?;
        let display = unsafe { Display::with_device(&device, None) }.map_err(|e| e.to_string())?;
        let template = ConfigTemplateBuilder::new().with_surface_type(ConfigSurfaceTypes::empty()).build();
        let config =
            unsafe { display.find_configs(template) }.map_err(|e| e.to_string())?.next().ok_or("no EGL config")?;
        let attrs = ContextAttributesBuilder::new().with_context_api(ctx_api).build(None);
        let ctx = unsafe { display.create_context(&config, &attrs) }
            .map_err(|e| e.to_string())?
            .make_current_surfaceless()
            .map_err(|e| e.to_string())?;
        let gl = unsafe { glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s).cast()) };
        let version = unsafe { gl.get_parameter_string(glow::VERSION) };
        let renderer = unsafe { OpenGl::new_from_function_cstr(|s| display.get_proc_address(s).cast()) }
            .map_err(|e| format!("femtovg: {e:?}"))?;
        let mut canvas = Canvas::new(renderer).map_err(|e| format!("femtovg: {e:?}"))?;
        canvas.set_size(W, H, 1.0);
        let image = canvas
            .create_image_empty(W as usize, H as usize, PixelFormat::Rgba8, ImageFlags::empty())
            .map_err(|e| format!("femtovg image: {e:?}"))?;
        canvas.set_render_target(RenderTarget::Image(image));
        let fonts = font_files
            .iter()
            .map(|f| canvas.add_font_mem(f).map_err(|e| format!("femtovg font: {e:?}")))
            .collect::<Result<_, _>>()?;
        Ok(Self { canvas, gl, fonts, _ctx: ctx, api: format!("{api}: {version}") })
    }

    pub fn render(&mut self, ops: &[Op]) {
        let c = &mut self.canvas;
        c.clear_rect(0, 0, W, H, col(dash::BG));
        for op in ops {
            match op {
                Op::FillRRect { rect, color } => c.fill_path(&path(&rect.to_path(0.1)), &Paint::color(col(*color))),
                Op::StrokeRRect { rect, width, color } => c.stroke_path(
                    &path(&dash::inset(rect, *width).to_path(0.1)),
                    &Paint::color(col(*color)).with_line_width(*width as f32),
                ),
                Op::StrokePath { path: p, width, color } => c.stroke_path(
                    &path(p),
                    &Paint::color(col(*color))
                        .with_line_width(*width as f32)
                        .with_line_cap(LineCap::Round)
                        .with_line_join(LineJoin::Round),
                ),
                Op::FillGradient { path: p, y0, y1, c0, c1 } => {
                    c.fill_path(&path(p), &Paint::linear_gradient(0.0, *y0 as f32, 0.0, *y1 as f32, col(*c0), col(*c1)))
                }
                Op::Text { .. } => panic!("shape() the display list first"),
                Op::Glyphs { runs, color } => {
                    for run in runs {
                        let paint = Paint::color(col(*color)).with_font_size(run.size);
                        let glyphs = run.glyphs.iter().map(|&(id, x, y)| PositionedGlyph { x, y, glyph_id: id as u16 });
                        let _ = c.fill_glyph_run(self.fonts[run.font], &[], glyphs, &paint);
                    }
                }
            }
        }
        c.flush();
        unsafe { self.gl.finish() };
    }

    pub fn rgba(&mut self) -> Vec<u8> {
        let img = self.canvas.screenshot().expect("screenshot");
        img.pixels().flat_map(|p| [p.r, p.g, p.b, p.a]).collect()
    }
}
