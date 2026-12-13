//! phase-4/01m: the EV charging station example app
//! (examples/apps/charger/charger.gp with crates/glidepane/examples/apps/charger.rs)
//! driven through its flows.

#[path = "../examples/apps/charger.rs"]
#[allow(dead_code)]
mod charger;

use charger::State;
use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    charger: std::rc::Rc<std::cell::RefCell<charger::Charger>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/charger/charger.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let charger = charger::setup_shared(&mut ui);
        let mut app = App { ui, charger, t: 0.0 };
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

    /// Box (x, y, w, h) of the `nth` element whose text is `label`.
    fn find(&self, label: &str, nth: usize) -> Option<[f64; 4]> {
        let d = self.ui.dump();
        let needle = format!("\"text\":\"{label}\"");
        let pos = d.match_indices(&needle).map(|m| m.0).nth(nth)?;
        let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
        let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
        Some([v[0], v[1], v[2], v[3]])
    }

    fn tap_at(&mut self, x: f64, y: f64) {
        self.ui.pointer(x, y, true);
        self.run(50.0);
        self.ui.pointer(x, y, false);
        self.run(300.0);
    }

    fn tap(&mut self, label: &str) {
        let b = self.find(label, 0).unwrap_or_else(|| panic!("no {label:?}"));
        self.tap_at(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
    }

    fn hold(&mut self, label: &str, ms: f64) {
        let b = self.find(label, 0).unwrap();
        let (x, y) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
        self.ui.pointer(x, y, true);
        self.run(ms);
        self.ui.pointer(x, y, false);
        self.run(300.0);
    }

    fn text(&self, name: &str) -> String {
        self.ui.get(name).map(|v| v.text()).unwrap_or_default()
    }

    fn state(&self) -> State {
        self.charger.borrow().state
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn plug_in_charge_to_the_limit_and_unplug() {
    let mut app = App::new();
    assert_eq!(app.state(), State::Idle);
    assert!(app.find("Plug in to charge", 0).is_some());
    app.run(charger::PLUG_MS);
    assert_eq!(app.state(), State::Plugged, "a car arrives by itself");
    assert_eq!(app.text("state"), "plugged");
    assert!(app.find("Battery 22 %", 0).is_some());
    app.tap("90 %");
    assert_eq!(app.text("limit"), "1");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_charger_plugged", &app.draw(), ARCH);

    app.tap("Start charging");
    assert_eq!(app.state(), State::Charging);
    app.run(10000.0);
    let c = app.charger.borrow();
    assert!(c.power > 45.0 && c.power <= charger::MAX_KW + 1.0, "full power below 50 %: {}", c.power);
    assert!(c.energy > 5.0 && c.soc > 30.0, "{} kWh, {} %", c.energy, c.soc);
    let cost = format!("{:.2}", c.energy * charger::TARIFF);
    drop(c);
    assert_eq!(app.text("cost"), cost, "cost follows the energy");
    assert!(app.text("eta").starts_with("Ready about "));
    assert!(app.find("to 90 %", 0).is_some());

    for _ in 0..300 {
        if app.state() != State::Charging {
            break;
        }
        app.run(500.0);
    }
    assert_eq!(app.state(), State::Done, "stops at the limit");
    let c = app.charger.borrow();
    assert!(c.soc >= 90.0 && c.soc < 91.0, "{}", c.soc);
    assert!(c.power == 0.0);
    drop(c);
    assert_eq!(app.text("ended"), "Battery at 90 %");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_charger_done", &app.draw(), ARCH);
    app.run(charger::UNPLUG_MS + 200.0);
    assert_eq!(app.state(), State::Idle, "the cable is unplugged");
}

#[test]
fn stop_needs_a_hold() {
    let mut app = App::new();
    app.run(charger::PLUG_MS);
    app.tap("Start charging");
    app.run(5000.0);
    app.hold("Stop charging", 500.0);
    assert_eq!(app.state(), State::Charging, "a short press does not stop");
    app.hold("Stop charging", 1700.0);
    assert_eq!(app.state(), State::Done);
    assert_eq!(app.text("ended"), "Stopped by you");
}

#[test]
fn a_fault_stops_charging_and_retry_returns() {
    let mut app = App::new();
    app.run(charger::PLUG_MS);
    app.tap("Start charging");
    app.run(4000.0);
    let energy = app.charger.borrow().energy;
    app.charger.borrow_mut().fault = Some((
        "Insulation fault".into(),
        "The station stopped charging and is safe. Unplug and plug in again, or call service (E-12).".into(),
    ));
    app.run(500.0);
    assert_eq!(app.state(), State::Fault);
    assert_eq!(app.charger.borrow().power, 0.0);
    assert!((app.charger.borrow().energy - energy).abs() < 0.2, "no energy after the fault");
    assert!(app.find("Insulation fault", 0).is_some());
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_charger_fault", &app.draw(), ARCH);
    app.tap("Try again");
    assert_eq!(app.state(), State::Plugged);
}

#[test]
fn charging_in_three_themes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(charger::PLUG_MS);
        app.tap("Start charging");
        app.run(8000.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_charger_{t}"), &app.draw(), ARCH);
    }
}
