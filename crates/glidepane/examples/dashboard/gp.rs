//! The dashboard screen: examples/ui/dashboard.gp (default, phase-1/05) or
//! another `.gp` file fed by the simulation, or the Rust-built one (`--rust`).
//! `--screen NAME` picks a screen of the file; a screen that declares
//! `in step: int` gets step + 1 every 1500 ms (bench/animations, phase-1/07).
//! With `ANIM_SECONDS` set, the window records frames while something moves
//! and prints one JSON line before it exits.
//! Kept apart from window.rs and main.rs (phase-0 code count).

use crate::window::Dash;
use glidepane::core::scene::{IRect, Scene};
use glidepane::demo::Sim;
use glidepane::ui::Ui;
use std::path::Path;
use std::time::Instant;

/// The screen shown in the window.
pub enum Screen {
    Rust(Box<Dash>),
    Gp(Box<GpDash>),
}

/// The reference dashboard in the UI language.
pub const DEFAULT_GP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/ui/dashboard.gp");

impl Screen {
    /// `--rust`, `--gp FILE` or the default `.gp` dashboard.
    pub fn from_args(rust: bool, gp: Option<&str>, screen: Option<&str>) -> Result<Screen, String> {
        Ok(if rust {
            Screen::Rust(Box::new(Dash::new()))
        } else {
            Screen::Gp(Box::new(GpDash::new(Path::new(gp.unwrap_or(DEFAULT_GP)), screen)?))
        })
    }

    /// Advances from 0 to `at` ms in 60 Hz steps (headless frame dumps).
    pub fn seek(&mut self, at: f64) {
        let mut t = 0.0;
        while t < at {
            t = (t + 1000.0 / 60.0).min(at);
            self.advance(Some(t));
        }
    }

    /// Called by the window after each drawn frame; true: time to exit.
    pub fn on_frame(&mut self, render_ms: f64) -> bool {
        match self {
            Screen::Gp(g) => g.rec.as_mut().is_some_and(|r| r.frame(render_ms, &g.screen)),
            Screen::Rust(_) => false,
        }
    }

    pub fn scene(&self) -> &Scene {
        match self {
            Screen::Rust(d) => &d.scene,
            Screen::Gp(g) => g.ui.scene(),
        }
    }

    /// Advances to `now` ms (None: the wall clock); returns the damage.
    pub fn advance(&mut self, now: Option<f64>) -> Vec<IRect> {
        match self {
            Screen::Rust(d) => d.advance(now),
            Screen::Gp(g) => g.advance(now),
        }
    }
}

/// A `.gp` screen fed by the simulation.
pub struct GpDash {
    pub ui: Ui,
    pub sim: Sim,
    pub start: Instant,
    pub next_step: f64,
    pub pointer: (f64, f64),
    pub down: bool,
    pub screen: String,
    pub step: i64,
    pub rec: Option<Recorder>,
}

/// The step interval of bench/animations.
pub const ANIM_STEP_MS: f64 = 1500.0;
/// A frame interval above this while something moves counts as dropped.
pub const DROPPED_MS: f64 = 25.0;

/// Frame records of a window run (`ANIM_SECONDS`).
pub struct Recorder {
    pub start: Instant,
    pub seconds: f64,
    pub render: Vec<f64>,
    pub interval: Vec<f64>,
    pub last: Option<Instant>,
    /// No damage since the last frame: the next interval is not "while moving".
    pub idle: bool,
    /// Every frame: (ms since start, render ms, 1 if a tick with nothing to
    /// draw came before it); bench/animations/run.py applies the same rule to
    /// every toolkit from these.
    pub frames: Vec<(f64, f64, u8)>,
}

impl Recorder {
    fn frame(&mut self, render_ms: f64, screen: &str) -> bool {
        let now = Instant::now();
        self.frames.push((now.duration_since(self.start).as_secs_f64() * 1e3, render_ms, self.idle as u8));
        if let (Some(last), false) = (self.last, self.idle) {
            self.interval.push(now.duration_since(last).as_secs_f64() * 1e3);
            self.render.push(render_ms);
        }
        self.last = Some(now);
        self.idle = false;
        if now.duration_since(self.start).as_secs_f64() < self.seconds {
            return false;
        }
        let dropped = self.interval.iter().filter(|&&i| i > DROPPED_MS).count();
        let (render, interval) = if self.interval.is_empty() {
            ("null".into(), "null".into())
        } else {
            (crate::stats(&mut self.render.clone()), crate::stats(&mut self.interval.clone()))
        };
        println!(
            "{{\"mode\":\"anim\",\"screen\":\"{screen}\",\"seconds\":{},\"moving_frames\":{},\"dropped\":{dropped},\"dropped_over_ms\":{DROPPED_MS},\"render\":{render},\"interval\":{interval},\"frames\":[{}]}}",
            self.seconds,
            self.interval.len(),
            self.frames.iter().map(|(t, r, i)| format!("[{t:.3},{r:.3},{i}]")).collect::<Vec<_>>().join(",")
        );
        true
    }
}

impl GpDash {
    pub fn new(path: &Path, screen: Option<&str>) -> Result<Self, String> {
        let fonts = glidepane::demo::shared_fonts()?;
        let mut ui = Ui::load(path, screen, fonts)
            .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
        ui.on("toggle", |ui| {
            let running = !ui.get("running").is_some_and(|v| v.truthy());
            ui.set("running", running);
            println!("{{\"running\":{running}}}");
        });
        let sim = Sim::default();
        apply_sim(&mut ui, &sim);
        ui.frame(0.0);
        let start = Instant::now();
        let rec = std::env::var("ANIM_SECONDS").ok().and_then(|v| v.parse().ok()).map(|seconds| Recorder {
            start,
            seconds,
            render: vec![],
            interval: vec![],
            last: None,
            idle: true,
            frames: vec![],
        });
        let screen = ui.current_screen().to_string();
        Ok(Self { ui, sim, start, next_step: Sim::STEP_MS, pointer: (-1.0, -1.0), down: false, screen, step: 0, rec })
    }

    pub fn advance(&mut self, now: Option<f64>) -> Vec<IRect> {
        let now = now.unwrap_or_else(|| self.start.elapsed().as_secs_f64() * 1e3);
        while self.next_step <= now {
            self.sim.step();
            apply_sim(&mut self.ui, &self.sim);
            self.next_step += Sim::STEP_MS;
        }
        while (self.step + 1) as f64 * ANIM_STEP_MS <= now {
            self.step += 1;
            self.ui.set("step", self.step);
        }
        let damage = self.ui.frame(now);
        if let (Some(r), true) = (self.rec.as_mut(), damage.is_empty()) {
            r.idle = true;
        }
        damage
    }

    /// Sends the pointer state to the screen and prints emitted events.
    pub fn pointer(&mut self) {
        self.ui.pointer(self.pointer.0, self.pointer.1, self.down);
        for e in self.ui.take_events() {
            println!("{{\"event\":\"{e}\"}}");
        }
        use std::io::Write;
        std::io::stdout().flush().ok();
    }
}

/// Writes the simulation into a `.gp` dashboard's `in` values (names the
/// screen does not declare are ignored).
pub fn apply_sim(ui: &mut glidepane::ui::Ui, sim: &Sim) {
    let t = sim.tick as f32 * 0.033;
    ui.set("rpm", sim.rpm());
    ui.set("samples", sim.samples.clone());
    ui.set("temperature", format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()));
    ui.set("pressure", format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()));
    ui.set("output", format!("1 {}", 284 + sim.tick / 30));
}
