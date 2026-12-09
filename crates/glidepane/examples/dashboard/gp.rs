//! `dashboard --gp FILE` (phase-1/04b): a `.gp` screen in the window, fed by
//! the simulation; kept apart from the Rust dashboard (phase-0 code count).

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

impl Screen {
    pub fn scene(&self) -> &Scene {
        match self {
            Screen::Rust(d) => &d.scene,
            Screen::Gp(g) => g.ui.scene(),
        }
    }

    pub fn advance(&mut self) -> Vec<IRect> {
        match self {
            Screen::Rust(d) => d.advance(),
            Screen::Gp(g) => g.advance(),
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

    pub fn advance(&mut self) -> Vec<IRect> {
        let now = self.start.elapsed().as_secs_f64() * 1e3;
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
