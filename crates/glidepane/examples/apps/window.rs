//! A window for the example apps (CPU rendering into a softbuffer surface):
//! pointer, wheel and keys go to the `Ui`, `Ui::frame` runs every 16 ms.

use glidepane::core::scene::IRect;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

const TICK: Duration = Duration::from_micros(16_667);

struct Out {
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    r: CpuRenderer,
    pm: Pixmap,
}

struct App {
    ui: Ui,
    title: String,
    window: Option<Arc<Window>>,
    out: Option<Out>,
    pending: Vec<IRect>,
    start: Instant,
    next_tick: Instant,
    pointer: (f64, f64),
    down: bool,
    mods: ModifiersState,
    error: Option<String>,
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let (w, h) = (self.ui.scene().width, self.ui.scene().height);
        let attrs = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(PhysicalSize::new(w, h))
            .with_resizable(false);
        let window = Arc::new(el.create_window(attrs).map_err(|e| e.to_string())?);
        let ctx = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let mut surface = softbuffer::Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;
        surface.resize(NonZeroU32::new(w).unwrap(), NonZeroU32::new(h).unwrap()).map_err(|e| e.to_string())?;
        self.out = Some(Out { surface, r: CpuRenderer::new(Fonts::inter()?, 0), pm: Pixmap::new(w, h) });
        self.pending = vec![self.ui.scene().full_rect()];
        window.request_redraw();
        self.window = Some(window);
        Ok(())
    }

    /// Draws what changed; the whole buffer is copied (the window is small).
    fn redraw(&mut self) -> Result<(), String> {
        let Some(out) = self.out.as_mut() else { return Ok(()) };
        let regions = std::mem::take(&mut self.pending);
        if regions.is_empty() {
            return Ok(());
        }
        out.r.render(self.ui.scene(), &mut out.pm, &regions);
        let mut buf = out.surface.buffer_mut().map_err(|e| e.to_string())?;
        for (i, p) in out.pm.data.as_chunks::<4>().0.iter().enumerate() {
            buf[i] = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
        }
        buf.present().map_err(|e| e.to_string())
    }

    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1e3
    }

    fn input(&mut self) {
        self.next_tick = Instant::now();
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.open(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.error = Some(e);
                    el.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = (position.x, position.y);
                self.ui.at(self.now());
                self.ui.pointer(position.x, position.y, self.down);
                self.input();
            }
            WindowEvent::CursorLeft { .. } => {
                self.ui.pointer(-1e6, -1e6, false);
                self.input();
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.down = state == ElementState::Pressed;
                self.ui.at(self.now());
                self.ui.pointer(self.pointer.0, self.pointer.1, self.down);
                self.input();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64 * -40.0, y as f64 * -40.0),
                    MouseScrollDelta::PixelDelta(p) => (-p.x, -p.y),
                };
                self.ui.wheel(self.pointer.0, self.pointer.1, dx, dy);
                self.input();
            }
            WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            // the release of a held key goes to another window
            WindowEvent::Focused(false) => {
                self.ui.at(self.now());
                self.ui.key_up("Enter");
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let name = match &event.logical_key {
                    Key::Named(NamedKey::Space) => "Space".to_string(),
                    Key::Named(n) => format!("{n:?}"),
                    Key::Character(c) if !self.mods.control_key() => c.to_string(),
                    Key::Character(c) => c.to_lowercase(),
                    _ => return,
                };
                let shift = self.mods.shift_key() && matches!(event.logical_key, Key::Named(_));
                let ctrl = if self.mods.control_key() { "Ctrl+" } else { "" };
                self.ui.at(self.now());
                let key = format!("{ctrl}{}{name}", if shift { "Shift+" } else { "" });
                match (event.state, event.repeat) {
                    (ElementState::Released, _) => self.ui.key_up(&key),
                    (_, true) => self.ui.key_repeat(&key),
                    _ => self.ui.key_down(&key),
                }
                self.input();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if self.out.is_some() && now >= self.next_tick {
            let t = self.now();
            let damage = self.ui.frame(t);
            if !damage.is_empty() {
                self.pending.extend(damage);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            for e in self.ui.take_events() {
                eprintln!("event: {e}");
            }
            self.next_tick += TICK;
            if self.next_tick < now {
                self.next_tick = now + TICK;
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_tick));
    }
}

pub fn run(ui: Ui, name: &str) -> Result<(), String> {
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    let mut app = App {
        ui,
        title: format!("Glidepane example: {name}"),
        window: None,
        out: None,
        pending: vec![],
        start: Instant::now(),
        next_tick: Instant::now(),
        pointer: (0.0, 0.0),
        down: false,
        mods: ModifiersState::empty(),
        error: None,
    };
    el.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}
