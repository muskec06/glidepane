//! phase-4/01o: the intercom and home panel example app
//! (examples/apps/intercom/intercom.gp with
//! crates/glidepane/examples/apps/intercom.rs) driven through its flows.

#[path = "../examples/apps/intercom.rs"]
#[allow(dead_code)]
mod intercom;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use intercom::Call;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    flat: std::rc::Rc<std::cell::RefCell<intercom::Intercom>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/intercom/intercom.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let flat = intercom::setup_shared(&mut ui);
        let mut app = App { ui, flat, t: 0.0 };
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

    fn call(&self) -> Call {
        self.flat.borrow().call
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn a_visitor_rings_and_the_door_is_opened() {
    let mut app = App::new();
    assert_eq!(app.text("page"), "1", "starts on Home");
    assert_eq!(app.flat.borrow().camera.len(), 100, "the camera clip");
    assert_eq!(app.flat.borrow().frames, 1, "the empty entrance, decoded once");
    app.run(intercom::RING_MS);
    assert!(app.flat.borrow().frames > 30, "the visitor walks up");
    // App::new ran 1 s, so the ring came 1 s (10 frames) ago, at the bell frame
    let i = app.flat.borrow().camera_index();
    assert!((intercom::BELL_FRAME + 8..=intercom::BELL_FRAME + 11).contains(&i), "{i}");
    assert_eq!(app.call(), Call::Ringing);
    assert_eq!(app.text("page"), "0", "a ring shows the door");
    assert!(app.find("Someone is at the door", 0).is_some());
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_intercom_ringing", &app.draw(), ARCH);

    app.tap("Answer");
    assert_eq!(app.call(), Call::Talking);
    app.run(4000.0);
    assert_eq!(app.text("call_time"), "0:04");
    app.tap("Mute");
    assert_eq!(app.text("muted"), "true");
    assert!(app.find("Unmute", 0).is_some());

    app.hold("Open door", 400.0);
    assert!(!app.flat.borrow().door_open(), "a short press does not open");
    app.hold("Open door", 1200.0);
    assert!(app.flat.borrow().door_open());
    assert_eq!(app.text("door_open"), "true");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_intercom_talking", &app.draw(), ARCH);
    app.tap("Hang up");
    assert_eq!(app.call(), Call::Idle);
    app.run(intercom::OPEN_MS);
    assert_eq!(app.text("door_open"), "false", "locks again");
    let log = app.flat.borrow().log.clone();
    assert_eq!(log[0][1], "Answered");
    assert!(log[0][2].starts_with("Call 0:0"), "{}", log[0][2]);
    assert_eq!(log[1][1], "Door opened");
}

#[test]
fn a_missed_call_is_counted_until_the_log_is_seen() {
    let mut app = App::new();
    app.run(intercom::RING_MS + intercom::RING_FOR_MS + 200.0);
    assert_eq!(app.call(), Call::Idle);
    assert_eq!(app.text("missed"), "1");
    app.tap("Log");
    assert_eq!((app.text("page"), app.text("missed")), ("2".into(), "0".into()));
    assert!(app.find("Missed call", 0).is_some());
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_intercom_log", &app.draw(), ARCH);

    // a declined call
    let t = app.flat.borrow().t;
    app.flat.borrow_mut().ring_at = Some(t + 100.0);
    app.run(300.0);
    assert_eq!(app.call(), Call::Ringing);
    app.tap("Decline");
    assert_eq!(app.call(), Call::Idle);
    assert_eq!(app.flat.borrow().log[0][1], "Declined");
}

#[test]
fn lights_blinds_and_scenes() {
    let mut app = App::new();
    app.flat.borrow_mut().ring_at = None;
    app.tap("Bedroom");
    assert_eq!(app.text("room"), "2");
    app.tap("Light");
    assert_eq!(app.flat.borrow().rooms[2][0], 1.0);
    assert_eq!(app.text("lights_on"), "3");
    // brightness slider at 75 % of its 400 px
    let b = app.find("Brightness", 0).unwrap();
    app.tap_at(b[0] + 300.0, b[1] + 30.0);
    assert!((app.flat.borrow().rooms[2][1] - 0.75).abs() < 0.02, "{}", app.flat.borrow().rooms[2][1]);
    app.tap("Open");
    assert_eq!(app.flat.borrow().rooms[2][2], 1.0);
    app.ui.key("Tab");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());

    app.tap("Movie");
    assert_eq!(app.text("scene"), "2");
    let rooms = app.flat.borrow().rooms;
    assert!(rooms.iter().all(|r| r[2] == 0.0), "blinds closed for a film");
    assert_eq!(app.text("lights_on"), "2");
    app.tap("Kitchen");
    app.tap("Light");
    assert_eq!(app.text("scene"), "-1", "a change by hand leaves the scene");
}

#[test]
fn home_in_three_themes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(500.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_intercom_{t}"), &app.draw(), ARCH);
    }
}
