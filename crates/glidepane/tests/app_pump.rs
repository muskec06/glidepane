//! phase-4/01k: the pump example app (examples/apps/pump/pump.gp with
//! crates/glidepane/examples/apps/pump.rs) driven through its main flow.

#[path = "../examples/apps/pump.rs"]
#[allow(dead_code)]
mod pump;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use pump::State;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    pump: std::rc::Rc<std::cell::RefCell<pump::Pump>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/pump/pump.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let pump = pump::setup_shared(&mut ui);
        let mut app = App { ui, pump, t: 0.0 };
        app.run(1000.0);
        app
    }

    /// `ms` of app time in 60 Hz frames.
    fn run(&mut self, ms: f64) {
        let end = self.t + ms;
        while self.t < end {
            self.t = (self.t + 1000.0 / 60.0).min(end);
            self.ui.frame(self.t);
        }
    }

    /// Centre of the `nth` element whose text is `label`.
    fn find(&self, label: &str, nth: usize) -> (f64, f64) {
        let d = self.ui.dump();
        let needle = format!("\"text\":\"{label}\"");
        let pos = d.match_indices(&needle).map(|m| m.0).nth(nth).unwrap_or_else(|| panic!("no {label:?} #{nth}"));
        let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
        let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
        (v[0] + v[2] / 2.0, v[1] + v[3] / 2.0)
    }

    fn tap(&mut self, label: &str) {
        let (x, y) = self.find(label, 0);
        self.ui.pointer(x, y, true);
        self.run(50.0);
        self.ui.pointer(x, y, false);
        self.run(50.0);
    }

    fn hold(&mut self, label: &str, ms: f64) {
        let (x, y) = self.find(label, 0);
        self.ui.pointer(x, y, true);
        self.run(ms);
        self.ui.pointer(x, y, false);
        self.run(100.0);
    }

    fn text(&self, name: &str) -> String {
        self.ui.get(name).map(|v| v.text()).unwrap_or_default()
    }

    fn state(&self) -> State {
        self.pump.borrow().state
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn setpoint_entry_is_checked_and_the_pump_follows() {
    let mut app = App::new();
    assert_eq!(app.state(), State::Running);
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    app.tap("Edit");
    assert_eq!(app.text("editing"), "true");
    for k in ["7", "Apply"] {
        app.tap(k);
    }
    assert_eq!(app.text("entry_error"), "Enter a value from 1.0 to 6.0 bar", "7 bar is refused");
    assert_eq!(app.text("editing"), "true");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_pump_setpoint_error", &app.draw(), ARCH);
    for k in ["C", "5", ".", "5", "Apply"] {
        app.tap(k);
    }
    assert_eq!(app.text("editing"), "false");
    assert_eq!(app.pump.borrow().setpoint, 5.5);
    app.run(15_000.0);
    let p = app.pump.borrow().pressure;
    assert!((p - 5.5).abs() < 0.15, "pressure {p}");
    assert_eq!(app.state(), State::Running);
}

#[test]
fn overpressure_trips_and_needs_ack_and_reset() {
    let mut app = App::new();
    app.tap("Manual");
    assert_eq!(app.text("mode"), "1");
    assert!(app.ui.set("speed", 0.97)); // the operator drags the speed up
    app.run(8000.0);
    assert_eq!(app.state(), State::Tripped);
    assert_eq!(app.text("banner"), "High discharge pressure: pump tripped");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_pump_tripped", &app.draw(), ARCH);
    // Reset does nothing while the alarm is open; Start is disabled
    app.tap("Reset trip");
    app.tap("Start");
    assert_eq!(app.state(), State::Tripped);
    app.tap("Acknowledge");
    assert_eq!(app.text("banner"), "");
    app.tap("Reset trip");
    assert_eq!(app.state(), State::Stopped);
    app.tap("Auto");
    app.tap("Start");
    assert_eq!(app.state(), State::Running);
}

#[test]
fn stop_needs_a_hold() {
    let mut app = App::new();
    app.hold("Stop", 600.0);
    assert_eq!(app.state(), State::Running, "a short press does not stop the pump");
    app.hold("Stop", 1700.0);
    assert_eq!(app.state(), State::Stopped);
    app.run(10_000.0);
    assert!(app.pump.borrow().flow < 5.0);
}

#[test]
fn running_in_three_themes() {
    let mut app = App::new();
    app.run(4000.0);
    for t in ["dark", "light", "contrast"] {
        assert!(app.ui.set_theme(t, 0.0));
        app.run(100.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_pump_{t}"), &app.draw(), ARCH);
    }
}
