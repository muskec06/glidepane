//! GPU renderer on vello_gpu + wgpu 30 (D-008). Draws the whole scene each
//! frame into a texture view: an offscreen texture (headless, tests) or a
//! window surface (the caller's). Same command list as the CPU renderer.

use crate::prep::{Cmd, Prep, replay};
use crate::text::Fonts;
use crate::{Pixmap, Renderer};
use glidepane_core::scene::ImageData;
use glidepane_core::scene::{IRect, Scene};
use std::collections::HashMap;
use std::sync::Arc;
use vello_gpu::{RenderSize, RenderTargetConfig, Resources};

pub use wgpu;

type Pipeline = (vello_gpu::Renderer, Resources, wgpu::TextureView, (u16, u16, wgpu::TextureFormat));

pub struct GpuRenderer {
    prep: Prep,
    bindings: vello_gpu::TextureBindings,
    textures: HashMap<usize, (u64, ImageData)>,
    next_texture: u64,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    renderer: Option<Pipeline>,
    scene: Option<vello_gpu::Scene>,
    offscreen: Option<wgpu::Texture>,
    readback: bool,
    pub adapter: String,
}

/// `backends`: e.g. `wgpu::Backends::VULKAN | wgpu::Backends::GL`.
pub fn request_device(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = pollster::block_on(
        instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: surface, ..Default::default() }),
    )
    .map_err(|e| format!("no GPU adapter: {e}"))?;
    let (device, queue) = pollster::block_on(
        adapter.request_device(&wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() }),
    )
    .map_err(|e| e.to_string())?;
    Ok((adapter, device, queue))
}

impl GpuRenderer {
    pub fn new(fonts: Fonts, adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let i = adapter.get_info();
        Self {
            prep: Prep::new(fonts),
            bindings: vello_gpu::TextureBindings::new(),
            textures: HashMap::new(),
            next_texture: 0,
            device,
            queue,
            renderer: None,
            scene: None,
            offscreen: None,
            readback: true,
            adapter: format!("{} ({:?})", i.name, i.backend),
        }
    }

    /// Headless: its own device on the given backends.
    pub fn headless(fonts: Fonts, backends: wgpu::Backends) -> Result<Self, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = backends;
        let instance = wgpu::Instance::new(desc);
        let (adapter, device, queue) = request_device(&instance, None)?;
        Ok(Self::new(fonts, &adapter, device, queue))
    }

    /// Draws the whole scene into `view` (format `format`, scene-sized).
    pub fn draw(&mut self, scene: &Scene, view: &wgpu::TextureView, format: wgpu::TextureFormat) {
        let (w, h) = (scene.width as u16, scene.height as u16);
        if self.renderer.as_ref().is_none_or(|r| r.3 != (w, h, format)) {
            let (r, res) = vello_gpu::Renderer::new(
                &self.device,
                &self.queue,
                &RenderTargetConfig { format, width: w, height: h },
            );
            let depth = r.create_depth_texture_view(&RenderSize { width: w, height: h });
            self.renderer = Some((r, res, depth, (w, h, format)));
        }
        let mut vs = match self.scene.take() {
            Some(s) if s.width() == w && s.height() == h => s,
            _ => vello_gpu::Scene::new(w, h),
        };
        vs.reset();
        let mut cmds = self.prep.commands(scene, scene.full_rect().to_rect());
        for c in &mut cmds {
            if let Cmd::FillRect { image: Some(img), paint, .. } = c {
                let id = self.texture(img);
                *paint = vello_cpu::Image {
                    image: vello_cpu::ImageSource::external_texture(
                        vello_gpu::TextureId(id),
                        vello_gpu::TextureRegion::Full,
                        true,
                    ),
                    sampler: Default::default(),
                }
                .into();
            }
        }
        let (renderer, res, depth, _) = self.renderer.as_mut().expect("renderer");
        replay!(&mut vs, res, cmds);
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        renderer
            .render(
                &vs,
                res,
                &mut enc,
                vello_gpu::RenderTarget { view, depth_view: Some(depth) },
                &self.bindings,
                vello_gpu::RenderOptions::default(),
            )
            .expect("vello_gpu render");
        self.queue.submit([enc.finish()]);
        self.scene = Some(vs);
        self.prep.evict_images();
        let bindings = &mut self.bindings;
        self.textures.retain(|_, (id, img)| {
            let keep = Arc::strong_count(&img.0) > 1;
            if !keep {
                bindings.remove(vello_gpu::TextureId(*id));
            }
            keep
        });
    }

    /// Uploads an image once (premultiplied RGBA8) and binds it; returns its id.
    fn texture(&mut self, img: &ImageData) -> u64 {
        let key = Arc::as_ptr(&img.0) as usize;
        if let Some((id, _)) = self.textures.get(&key) {
            return *id;
        }
        let (w, h) = (img.0.width.max(1), img.0.height.max(1));
        let mut data = img.0.rgba.clone();
        for px in data.chunks_mut(4) {
            let a = px[3] as u16;
            for c in &mut px[..3] {
                *c = ((*c as u16 * a + 127) / 255) as u8;
            }
        }
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glidepane image"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.next_texture += 1;
        let id = self.next_texture;
        self.bindings.insert(vello_gpu::TextureId(id), tex.create_view(&wgpu::TextureViewDescriptor::default()));
        // keep the image alive so its address is not reused by another image
        self.textures.insert(key, (id, img.clone()));
        id
    }

    /// Without readback, `Renderer::render` only draws and waits for the
    /// GPU (for timing); the target pixmap is left as it was.
    pub fn set_readback(&mut self, on: bool) {
        self.readback = on;
    }

    /// Waits until submitted work is done (for timing and readback).
    pub fn wait(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    fn offscreen_texture(&mut self, w: u32, h: u32) -> wgpu::Texture {
        match self.offscreen.take() {
            Some(t) if t.width() == w && t.height() == h => t,
            _ => self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            }),
        }
    }

    fn readback(&mut self, scene: &Scene) -> Vec<u8> {
        let (w, h) = (scene.width, scene.height);
        let tex = self.offscreen_texture(w, h);
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw(scene, &view, wgpu::TextureFormat::Rgba8Unorm);
        let row = (w * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        self.wait();
        let out = {
            let data = buf.slice(..).get_mapped_range().expect("mapped range");
            data.chunks_exact(row as usize).flat_map(|r| r[..(w * 4) as usize].to_vec()).collect()
        };
        self.offscreen = Some(tex);
        out
    }
}

impl Renderer for GpuRenderer {
    fn name(&self) -> &'static str {
        "vello_gpu"
    }

    /// Headless: redraws the whole scene (GPU) if any region is given, then
    /// reads it back into `target`.
    fn render(&mut self, scene: &Scene, target: &mut Pixmap, regions: &[IRect]) {
        if regions.is_empty() {
            return;
        }
        if !self.readback {
            let tex = self.offscreen_texture(scene.width, scene.height);
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            self.draw(scene, &view, wgpu::TextureFormat::Rgba8Unorm);
            self.wait();
            self.offscreen = Some(tex);
            return;
        }
        let data = self.readback(scene);
        *target = Pixmap { width: scene.width, height: scene.height, data };
    }
}
