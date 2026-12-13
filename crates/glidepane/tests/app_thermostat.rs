//! phase-4/01n: the thermostat example app
//! (examples/apps/thermostat/thermostat.gp with
//! crates/glidepane/examples/apps/thermostat.rs) driven through its flows.

#[path = "../examples/apps/thermostat.rs"]
#[allow(dead_code)]
mod thermostat;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    house: std::rc::Rc<std::cell::RefCell<thermostat::Thermostat>>,
    t: f64,
}

impl App {
    fn new() -> App {
        App::sized(None)
    }

    fn sized(display: Option<(f64, f64)>) -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/thermostat/thermostat.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        if let Some((w, h)) = display {
            ui.set_display(w, h).unwrap();
        }
        let house = thermostat::setup_shared(&mut ui);
        let mut app = App { ui, house, t: 0.0 };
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

    /// The plus button of the Stepper labelled `label` (200 wide, its box 18 below the label).
    fn plus(&mut self, label: &str) {
        let b = self.find(label, 0).unwrap();
        self.tap_at(b[0] + 200.0 - 21.0, b[1] + 18.0 + 21.0);
    }

    /// The dial's centre: its "Target" text is 56 below the dial's top, 220 wide.
    fn dial(&self) -> (f64, f64) {
        let b = self.find("Target", 0).unwrap();
        (b[0] + 110.0, b[1] - 56.0 + 110.0)
    }

    fn num(&self, name: &str) -> f64 {
        self.ui.get(name).map_or(f64::NAN, |v| v.num())
    }

    fn text(&self, name: &str) -> String {
        self.ui.get(name).map(|v| v.text()).unwrap_or_default()
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn schedule_sets_the_target_and_a_hold_lasts_to_the_next_period() {
    let mut app = App::new();
    assert_eq!((app.text("today"), app.text("clock")), ("Wednesday".into(), "08:29".into()));
    assert_eq!(app.num("target"), 21.0, "Wake period");
    assert_eq!(app.text("action"), "heating", "20.4 °C is below 21");
    app.run(2000.0);
    assert_eq!(app.text("clock"), "08:31");
    assert_eq!(app.num("target"), 17.0, "Leave started");
    assert_eq!(app.text("action"), "idle");
    assert_eq!(app.text("next"), "Next: Return at 17:30, 21.0 °C");

    // plus button (right of the dial), then two keys on the focused dial
    let (x, y) = app.dial();
    app.tap_at(x + 110.0 + 20.0 + 36.0, y);
    assert_eq!(app.num("target"), 17.5);
    assert_eq!(app.text("held"), "true");
    app.tap_at(x, y);
    app.ui.key("ArrowUp");
    app.ui.key("ArrowUp");
    app.run(200.0);
    assert_eq!(app.num("target"), 18.5);
    assert!(app.text("next").starts_with("Holding 18.5 °C until 17:30"), "{}", app.text("next"));
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_thermostat_held", &app.draw(), ARCH);

    app.tap("Resume schedule");
    assert_eq!((app.num("target"), app.text("held")), (17.0, "false".into()));
    app.tap_at(x - 110.0 - 20.0 - 36.0, y);
    assert_eq!(app.num("target"), 16.5, "minus button");
    // the hold ends when the next period starts
    app.house.borrow_mut().minute = 2.0 * 1440.0 + 17.0 * 60.0 + 29.5;
    app.run(1000.0);
    assert_eq!((app.num("target"), app.text("held")), (21.0, "false".into()));
}

#[test]
fn modes_and_off() {
    let mut app = App::new();
    // Wednesday 07:00, in the Wake period (21 °C) for a while
    app.house.borrow_mut().minute = 2.0 * 1440.0 + 7.0 * 60.0;
    app.tap("Cool");
    assert_eq!(app.num("mode"), 1.0);
    app.run(300.0);
    assert_eq!(app.text("action"), "idle", "20.4 °C is not above 21");
    app.tap("Off");
    assert_eq!(app.num("mode"), 3.0);
    app.run(300.0);
    assert_eq!(app.text("action"), "idle");
    assert!(app.find("Off", 1).is_some(), "the dial says Off");
    let before = app.num("target");
    let (x, y) = app.find("Off", 1).map(|b| (b[0] + 110.0, b[1] - 56.0 + 110.0)).unwrap();
    app.tap_at(x + 110.0 + 20.0 + 36.0, y);
    assert_eq!(app.num("target"), before, "plus is disabled when off");
    app.tap("Heat");
    app.run(300.0);
    assert_eq!(app.text("action"), "heating");
}

#[test]
fn edit_the_weekly_schedule() {
    let mut app = App::new();
    app.tap("Schedule");
    assert_eq!((app.num("page"), app.num("day")), (1.0, 2.0), "today is selected");
    app.tap("Fri");
    app.tap("Return");
    assert_eq!((app.num("day"), app.num("period")), (4.0, 2.0));
    // minutes up (15 min steps) on the TimePicker, plus on the Stepper
    let b = app.find("Starts at", 0).unwrap();
    app.tap_at(b[0] + 200.0 - 84.0 + 32.0, b[1] + 18.0 + 4.0 + 16.0);
    app.plus("Temperature");
    let h = app.house.borrow().schedule;
    assert_eq!((h[4][4], h[4][5]), (1065.0, 21.5), "Friday Return 17:45, 21.5 °C");
    assert_eq!(h[3][4], 1050.0, "Thursday unchanged");
    assert!(app.find("17:45", 0).is_some() && app.find("21.5 °C", 0).is_some());
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_thermostat_schedule", &app.draw(), ARCH);

    app.tap("Copy Friday to every day");
    let h = app.house.borrow().schedule;
    assert!(h.iter().all(|r| r[4] == 1065.0 && r[5] == 21.5));
}

#[test]
fn home_in_three_themes_and_two_sizes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(500.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_thermostat_{t}"), &app.draw(), ARCH);
    }
    let mut app = App::sized(Some((1280.0, 800.0)));
    app.run(500.0);
    assert_eq!(app.ui.size(), (1280.0, 800.0));
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_thermostat_1280x800", &app.draw(), ARCH);
}
