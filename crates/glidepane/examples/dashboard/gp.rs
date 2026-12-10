//! The dashboard screen: examples/ui/dashboard.gp (default, phase-1/05) or
//! another `.gp` file fed by the simulation, or the Rust-built one (`--rust`).
//! `--screen NAME` picks a screen of the file; a screen that declares
//! `in step: int` gets step + 1 every 1500 ms (bench/animations, phase-1/07).
//! With `ANIM_SECONDS` set, the window records frames while something moves
//! and prints one JSON line before it exits. `GP_WATCH=a,b` prints
//! `{"a":"value"}` when one of those values changes after input.
//! `GP_THEME=name` picks the theme; `emit next_theme` cycles the themes.
//! Edited `.gp` files are reloaded (checked every 250 ms); the result is
//! printed as `{"reload":{"ms":..,"kept":..}}`, errors go to stderr.
//! Kept apart from window.rs and main.rs (phase-0 code count).

use crate::anim::{ANIM_STEP_MS, Recorder};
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
    /// `GP_WATCH` names and their last printed value.
    pub watch: Vec<(String, String)>,
    /// When to look at the files' stamps again (hot reload).
    pub next_check: f64,
}

/// How often the window looks for edited `.gp` files (ms).
const RELOAD_CHECK_MS: f64 = 250.0;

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
        // `GP_THEME=light` starts in that theme; `emit next_theme` moves to
        // the next one in 300 ms (phase-2/04).
        if let Ok(t) = std::env::var("GP_THEME") {
            if !ui.set_theme(&t, 0.0) {
                return Err(format!("no theme `{t}`; the files define: {}", ui.themes().join(", ")));
            }
        }
        ui.on("next_theme", |ui| {
            let names = ui.themes();
            let at = names.iter().position(|n| Some(n.as_str()) == ui.theme()).unwrap_or(0);
            if let Some(next) = names.get((at + 1) % names.len().max(1)) {
                ui.set_theme(next, 300.0);
                println!("{{\"theme\":\"{next}\"}}");
            }
        });
        let sim = Sim::default();
        apply_sim(&mut ui, &sim);
        ui.frame(0.0);
        let start = Instant::now();
        let rec = Recorder::from_env(start);
        let screen = ui.current_screen().to_string();
        let watch = std::env::var("GP_WATCH").unwrap_or_default();
        let watch = watch.split(',').filter(|n| !n.is_empty()).map(|n| (n.to_string(), text(&ui, n))).collect();
        let (pointer, down, next_step) = ((-1.0, -1.0), false, Sim::STEP_MS);
        Ok(Self { ui, sim, start, next_step, pointer, down, screen, step: 0, rec, watch, next_check: RELOAD_CHECK_MS })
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
        if now >= self.next_check {
            self.next_check = now + RELOAD_CHECK_MS;
            self.hot_reload(now);
        }
        let damage = self.ui.frame(now);
        if let (Some(r), true) = (self.rec.as_mut(), damage.is_empty()) {
            r.idle = true;
        }
        damage
    }

    /// Reloads the `.gp` files after an edit (phase-2/05); on errors the old
    /// UI stays and the diagnostics go to stderr.
    fn hot_reload(&mut self, now: f64) {
        if !self.ui.files_changed() {
            return;
        }
        match self.ui.reload(now) {
            Ok(r) => {
                apply_sim(&mut self.ui, &self.sim);
                println!("{{\"reload\":{{\"ms\":{:.1},\"kept\":{}}}}}", r.ms, r.kept);
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
            Err(errs) => {
                for e in errs {
                    eprintln!("{e}");
                }
                eprintln!("reload failed; the old UI stays");
            }
        }
    }

    /// Sends a key to the screen (events are printed by `pointer`).
    pub fn key(&mut self, key: &str) {
        self.ui.key(key);
    }

    /// Sends the pointer state to the screen and prints emitted events.
    pub fn pointer(&mut self) {
        self.ui.pointer(self.pointer.0, self.pointer.1, self.down);
        for e in self.ui.take_events() {
            println!("{{\"event\":\"{e}\"}}");
        }
        for (name, last) in &mut self.watch {
            let now = text(&self.ui, name);
            if now != *last {
                println!("{{{name:?}:{now:?}}}");
                *last = now;
            }
        }
        use std::io::Write;
        std::io::stdout().flush().ok();
    }
}

fn text(ui: &Ui, name: &str) -> String {
    ui.get(name).map(|v| v.text()).unwrap_or_default()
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
