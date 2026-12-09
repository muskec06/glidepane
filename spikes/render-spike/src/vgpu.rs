//! GPU candidate: vello_gpu (CPU strips + GPU raster, no compute) on wgpu,
//! headless: renders into a texture, waits for the GPU each frame.

use crate::dash::{H, Op, W};
use crate::text::GlyphRun;
use crate::vello_common_draw::vello_draw;
use vello_gpu::{RenderSize, RenderTargetConfig, Resources, Scene};

pub struct VelloGpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    depth: wgpu::TextureView,
    renderer: vello_gpu::Renderer,
    res: Resources,
    scene: Scene,
    pub adapter: String,
}

impl VelloGpu {
    pub fn new(backend: &str) -> Result<Self, String> {
        let backends = match backend {
            "gl" => wgpu::Backends::GL,
            "vulkan" => wgpu::Backends::VULKAN,
            other => return Err(format!("unknown wgpu backend {other:?} (gl|vulkan)")),
        };
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = backends;
        let instance = wgpu::Instance::new(desc);
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .map_err(|e| format!("no {backend} adapter: {e}"))?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let (renderer, res) = vello_gpu::Renderer::new(
            &device,
            &queue,
            &RenderTargetConfig { format: texture.format(), width: W as u16, height: H as u16 },
        );
        let depth = renderer.create_depth_texture_view(&RenderSize { width: W as u16, height: H as u16 });
        Ok(Self {
            adapter: format!("{} ({:?}, {})", info.name, info.backend, info.driver_info),
            device,
            queue,
            texture,
            view,
            depth,
            renderer,
            res,
            scene: Scene::new(W as u16, H as u16),
        })
    }

    pub fn render(&mut self, ops: &[Op]) {
        self.scene.reset();
        let res = &mut self.res;
        let mut glyphs = |scene: &mut Scene, run: &GlyphRun| {
            let _ = scene
                .glyph_run(res, &run.data)
                .font_size(run.size)
                .fill_glyphs(run.glyphs.iter().map(|&(id, x, y)| glifo::Glyph { id, x, y }));
        };
        vello_draw!(&mut self.scene, ops, glyphs, vello_gpu);
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.renderer
            .render(
                &self.scene,
                &mut self.res,
                &mut enc,
                vello_gpu::RenderTarget { view: &self.view, depth_view: Some(&self.depth) },
                &vello_gpu::TextureBindings::new(),
                vello_gpu::RenderOptions::default(),
            )
            .expect("vello_gpu render");
        self.queue.submit([enc.finish()]);
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    }

    pub fn rgba(&mut self) -> Vec<u8> {
        let row = (W * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * H) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        );
        self.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        let data = buf.slice(..).get_mapped_range().expect("mapped range");
        data.chunks_exact(row as usize).flat_map(|r| r[..(W * 4) as usize].to_vec()).collect()
    }
}
