//! Window mode of the dashboard example: a winit window drawn by the CPU
//! renderer through softbuffer, or by the GPU renderer into a wgpu surface.
//! Same protocol as bench/slint-dash: `LAUNCH_EPOCH_US` → one line
//! `{"first_frame_ms":..}` after the first frame is presented; `BENCH_FRAMES=N`
//! → after 30 warm-up frames and N measured ones, one line
//! `{"mode":"window",..}` and exit. The scene advances on a 60 Hz tick and a
//! frame is drawn only when something changed.
//!
//! `--gp FILE` runs a `.gp` screen instead of the Rust one (phase-1/04b): the
//! simulation sets its `in` values, the pointer goes to `Ui::pointer`, and each
//! emitted event is printed as `{"event":"name"}`; `toggle` flips `running`.
//! After the first frame `{"ready":true}` is printed.

use crate::stats;
use glidepane::core::anim::Animator;
use glidepane::core::reactive::Store;
use glidepane::core::scene::{IRect, Scene};
use glidepane::demo::{DashSignals, Sim, reference_dashboard};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const WARMUP: usize = 30;
const TICK: Duration = Duration::from_micros(16_667);

/// The screen shown in the window.
enum Screen {
    Rust(Box<Dash>),
    Gp(Box<GpDash>),
}

impl Screen {
    fn scene(&self) -> &Scene {
        match self {
            Screen::Rust(d) => &d.scene,
            Screen::Gp(g) => g.ui.scene(),
        }
    }

    fn advance(&mut self) -> Vec<IRect> {
        match self {
            Screen::Rust(d) => d.advance(),
            Screen::Gp(g) => g.advance(),
        }
    }
}

/// A `.gp` screen fed by the simulation.
struct GpDash {
    ui: Ui,
    sim: Sim,
    start: Instant,
    next_step: f64,
    pointer: (f64, f64),
    down: bool,
}

impl GpDash {
    fn new(path: &Path) -> Result<Self, String> {
        let fonts = glidepane::demo::shared_fonts()?;
        let mut ui =
            Ui::load(path, None, fonts).map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
        ui.on("toggle", |ui| {
            let running = !ui.get("running").is_some_and(|v| v.truthy());
            ui.set("running", running);
            println!("{{\"running\":{running}}}");
        });
        let sim = Sim::default();
        crate::apply_sim(&mut ui, &sim);
        ui.frame(0.0);
        Ok(Self { ui, sim, start: Instant::now(), next_step: Sim::STEP_MS, pointer: (-1.0, -1.0), down: false })
    }

    fn advance(&mut self) -> Vec<IRect> {
        let now = self.start.elapsed().as_secs_f64() * 1e3;
        while self.next_step <= now {
            self.sim.step();
            crate::apply_sim(&mut self.ui, &self.sim);
            self.next_step += Sim::STEP_MS;
        }
        self.ui.frame(now)
    }

    /// Sends the pointer state to the screen and prints emitted events.
    fn pointer(&mut self) {
        self.ui.pointer(self.pointer.0, self.pointer.1, self.down);
        for e in self.ui.take_events() {
            println!("{{\"event\":\"{e}\"}}");
        }
        use std::io::Write;
        std::io::stdout().flush().ok();
    }
}

/// The dashboard state, advanced by wall-clock time.
struct Dash {
    st: Store,
    sim: Sim,
    scene: Scene,
    sig: DashSignals,
    an: Animator,
    last: f64,
    start: Instant,
    next_step: f64,
}

impl Dash {
    fn new() -> Self {
        let mut st = Store::new();
        let sim = Sim::default();
        let (mut scene, sig) = reference_dashboard(&mut st, &sim, &glidepane::demo::shared_fonts().expect("fonts"));
        let mut an = Animator::new();
        let mut last = sim.rpm();
        sig.apply(&mut st, &mut an, &sim, &mut last, 0.0);
        scene.update(&st);
        Self { st, sim, scene, sig, an, last, start: Instant::now(), next_step: Sim::STEP_MS }
    }

    /// Advances to the current time; returns the damaged regions.
    fn advance(&mut self) -> Vec<IRect> {
        let now = self.start.elapsed().as_secs_f64() * 1e3;
        while self.next_step <= now {
            self.sim.step();
            self.sig.apply(&mut self.st, &mut self.an, &self.sim, &mut self.last, self.next_step);
            self.next_step += Sim::STEP_MS;
        }
        self.an.tick(&mut self.st, now);
        self.scene.update(&self.st);
        self.scene.take_damage(4)
    }
}

/// CPU output: the renderer keeps a full pixmap; damaged rows go to the
/// softbuffer buffer (older buffers also get the previous frames' damage).
struct CpuOut {
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    r: CpuRenderer,
    pm: Pixmap,
    history: Vec<Vec<IRect>>,
}

impl CpuOut {
    fn new(window: &Arc<Window>, fonts: Fonts, scene: &Scene) -> Result<Self, String> {
        let ctx = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let mut surface = softbuffer::Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;
        let (w, h) = (NonZeroU32::new(scene.width).unwrap(), NonZeroU32::new(scene.height).unwrap());
        surface.resize(w, h).map_err(|e| e.to_string())?;
        Ok(Self { surface, r: CpuRenderer::new(fonts, 0), pm: Pixmap::new(scene.width, scene.height), history: vec![] })
    }

    /// Renders `regions`; returns (render ms, present ms).
    fn frame(&mut self, scene: &Scene, regions: &[IRect]) -> Result<(f64, f64), String> {
        let t0 = Instant::now();
        self.r.render(scene, &mut self.pm, regions);
        let mut buf = self.surface.buffer_mut().map_err(|e| e.to_string())?;
        let age = buf.age() as usize;
        let copy: Vec<IRect> = if age == 0 || age > self.history.len() + 1 {
            vec![scene.full_rect()]
        } else {
            let older = self.history.iter().rev().take(age - 1).flatten().copied();
            regions.iter().copied().chain(older).collect()
        };
        let w = self.pm.width as usize;
        for r in &copy {
            for y in r.y as usize..(r.y + r.h) as usize {
                let row = y * w;
                for x in r.x as usize..(r.x + r.w) as usize {
                    let p = &self.pm.data[(row + x) * 4..(row + x) * 4 + 4];
                    buf[row + x] = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
                }
            }
        }
        let render = t0.elapsed().as_secs_f64() * 1e3;
        let damage: Vec<softbuffer::Rect> = copy
            .iter()
            .filter_map(|r| {
                Some(softbuffer::Rect { x: r.x, y: r.y, width: NonZeroU32::new(r.w)?, height: NonZeroU32::new(r.h)? })
            })
            .collect();
        let t1 = Instant::now();
        buf.present_with_damage(&damage).map_err(|e| e.to_string())?;
        self.history.push(regions.to_vec());
        if self.history.len() > 3 {
            self.history.remove(0);
        }
        Ok((render, t1.elapsed().as_secs_f64() * 1e3))
    }
}

#[cfg(feature = "gpu")]
struct GpuOut {
    surface: glidepane::render::gpu::wgpu::Surface<'static>,
    r: glidepane::render::gpu::GpuRenderer,
    format: glidepane::render::gpu::wgpu::TextureFormat,
}

#[cfg(feature = "gpu")]
impl GpuOut {
    fn new(el: &ActiveEventLoop, window: &Arc<Window>, fonts: Fonts, scene: &Scene) -> Result<Self, String> {
        use glidepane::render::gpu::{GpuRenderer, request_device, wgpu};
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(el.owned_display_handle()));
        desc.backends = match std::env::var("WGPU_BACKEND").as_deref() {
            Ok("gl") => wgpu::Backends::GL,
            Ok("vulkan") => wgpu::Backends::VULKAN,
            _ => wgpu::Backends::VULKAN | wgpu::Backends::GL,
        };
        let instance = wgpu::Instance::new(desc);
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let (adapter, device, queue) = request_device(&instance, Some(&surface))?;
        let caps = surface.get_capabilities(&adapter);
        // vello_gpu writes non-sRGB values: an sRGB target would encode them twice
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .ok_or("surface has no Bgra8Unorm/Rgba8Unorm format")?;
        let mut config =
            surface.get_default_config(&adapter, scene.width, scene.height).ok_or("surface not supported")?;
        config.format = format;
        surface.configure(&device, &config);
        let r = GpuRenderer::new(fonts, &adapter, device, queue);
        eprintln!("gpu: {}", r.adapter);
        Ok(Self { surface, r, format })
    }

    /// Draws the whole scene; returns (render ms incl. GPU wait, present ms).
    fn frame(&mut self, scene: &Scene) -> Result<(f64, f64), String> {
        use glidepane::render::gpu::wgpu;
        let tex = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            other => return Err(format!("surface texture: {other:?}")),
        };
        let t0 = Instant::now();
        let view = tex.texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.r.draw(scene, &view, self.format);
        self.r.wait();
        let render = t0.elapsed().as_secs_f64() * 1e3;
        let t1 = Instant::now();
        self.r.queue.present(tex);
        Ok((render, t1.elapsed().as_secs_f64() * 1e3))
    }
}

enum Out {
    Cpu(Box<CpuOut>),
    #[cfg(feature = "gpu")]
    Gpu(Box<GpuOut>),
}

struct App {
    gpu: bool,
    dash: Screen,
    window: Option<Arc<Window>>,
    out: Option<Out>,
    pending: Vec<IRect>,
    next_tick: Instant,
    bench_frames: usize,
    render: Vec<f64>,
    frame: Vec<f64>,
    error: Option<String>,
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let attrs = Window::default_attributes()
            .with_title("Glidepane dashboard")
            .with_inner_size(PhysicalSize::new(self.dash.scene().width, self.dash.scene().height))
            .with_resizable(false);
        let window = Arc::new(el.create_window(attrs).map_err(|e| e.to_string())?);
        let fonts = Fonts::inter()?;
        let out = if self.gpu {
            #[cfg(feature = "gpu")]
            {
                Out::Gpu(Box::new(GpuOut::new(el, &window, fonts, self.dash.scene())?))
            }
            #[cfg(not(feature = "gpu"))]
            return Err("built without --features gpu".into());
        } else {
            Out::Cpu(Box::new(CpuOut::new(&window, fonts, self.dash.scene())?))
        };
        self.pending = vec![self.dash.scene().full_rect()];
        self.out = Some(out);
        window.request_redraw();
        self.window = Some(window);
        Ok(())
    }

    fn redraw(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let Some(out) = self.out.as_mut() else { return Ok(()) };
        let regions = std::mem::take(&mut self.pending);
        if regions.is_empty() {
            return Ok(());
        }
        let t0 = Instant::now();
        let (render, _present) = match out {
            Out::Cpu(c) => c.frame(self.dash.scene(), &regions)?,
            #[cfg(feature = "gpu")]
            Out::Gpu(g) => g.frame(self.dash.scene())?,
        };
        let frame = t0.elapsed().as_secs_f64() * 1e3;
        if self.render.is_empty() {
            if let Some(ms) = since_launch_ms() {
                println!("{{\"first_frame_ms\":{ms:.1},\"note\":\"after the first frame was presented\"}}");
            }
            if matches!(self.dash, Screen::Gp(_)) {
                println!("{{\"ready\":true}}");
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
        }
        self.render.push(render);
        self.frame.push(frame);
        if self.bench_frames > 0 && self.render.len() == self.bench_frames + WARMUP {
            let name = match out {
                Out::Cpu(c) => c.r.name(),
                #[cfg(feature = "gpu")]
                Out::Gpu(g) => g.r.name(),
            };
            println!(
                "{{\"mode\":\"window\",\"renderer\":\"{name}\",\"frames\":{},\"render\":{},\"frame_with_present\":{},\"note\":\"render: scene draw into the buffer (CPU) or GPU draw incl. wait (GPU); frame_with_present adds the present call\"}}",
                self.bench_frames,
                stats(&mut self.render[WARMUP..].to_vec()),
                stats(&mut self.frame[WARMUP..].to_vec()),
            );
            el.exit();
        }
        Ok(())
    }

    /// Pointer input for a `.gp` screen; the next tick draws the result.
    fn pointer(&mut self, at: Option<(f64, f64)>, down: Option<bool>) {
        let Screen::Gp(g) = &mut self.dash else { return };
        if let Some(p) = at {
            g.pointer = p;
        }
        if let Some(d) = down {
            g.down = d;
        }
        g.pointer();
        self.next_tick = Instant::now();
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn fail(&mut self, el: &ActiveEventLoop, e: String) {
        self.error = Some(e);
        el.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(e) = self.open(el) {
                self.fail(el, e);
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw(el) {
                    self.fail(el, e);
                }
            }
            WindowEvent::CursorMoved { position, .. } => self.pointer(Some((position.x, position.y)), None),
            WindowEvent::CursorLeft { .. } => self.pointer(Some((-1.0, -1.0)), None),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.pointer(None, Some(state == ElementState::Pressed))
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                // fixed 800x480 scene: redraw everything into the same buffer size
                self.pending = vec![self.dash.scene().full_rect()];
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if self.out.is_some() && now >= self.next_tick {
            let damage = self.dash.advance();
            if !damage.is_empty() {
                self.pending.extend(damage);
                if self.pending.len() > 4 {
                    self.pending = vec![self.dash.scene().full_rect()];
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            self.next_tick += TICK;
            if self.next_tick < now {
                self.next_tick = now + TICK;
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_tick));
    }
}

fn since_launch_ms() -> Option<f64> {
    let launch: u128 = std::env::var("LAUNCH_EPOCH_US").ok()?.parse().ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_micros();
    Some(now.checked_sub(launch)? as f64 / 1000.0)
}

pub fn run(gpu: bool, gp: Option<&Path>) -> Result<(), String> {
    let dash = match gp {
        Some(p) => Screen::Gp(Box::new(GpDash::new(p)?)),
        None => Screen::Rust(Box::new(Dash::new())),
    };
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    let mut app = App {
        gpu,
        dash,
        window: None,
        out: None,
        pending: vec![],
        next_tick: Instant::now(),
        bench_frames: std::env::var("BENCH_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
        render: vec![],
        frame: vec![],
        error: None,
    };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}
