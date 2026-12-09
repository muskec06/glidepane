//! The dashboard screen: examples/ui/dashboard.gp (default, phase-1/05) or
//! another `.gp` file fed by the simulation, or the Rust-built one (`--rust`).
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
    pub fn from_args(rust: bool, gp: Option<&str>) -> Result<Screen, String> {
        Ok(if rust {
            Screen::Rust(Box::new(Dash::new()))
        } else {
            Screen::Gp(Box::new(GpDash::new(Path::new(gp.unwrap_or(DEFAULT_GP)))?))
        })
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
}

impl GpDash {
    pub fn new(path: &Path) -> Result<Self, String> {
        let fonts = glidepane::demo::shared_fonts()?;
        let mut ui =
            Ui::load(path, None, fonts).map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
        ui.on("toggle", |ui| {
            let running = !ui.get("running").is_some_and(|v| v.truthy());
            ui.set("running", running);
            println!("{{\"running\":{running}}}");
        });
        let sim = Sim::default();
        apply_sim(&mut ui, &sim);
        ui.frame(0.0);
        Ok(Self { ui, sim, start: Instant::now(), next_step: Sim::STEP_MS, pointer: (-1.0, -1.0), down: false })
    }

    pub fn advance(&mut self, now: Option<f64>) -> Vec<IRect> {
        let now = now.unwrap_or_else(|| self.start.elapsed().as_secs_f64() * 1e3);
        while self.next_step <= now {
            self.sim.step();
            apply_sim(&mut self.ui, &self.sim);
            self.next_step += Sim::STEP_MS;
        }
        self.ui.frame(now)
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
