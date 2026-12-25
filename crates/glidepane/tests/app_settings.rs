//! The device settings example app
//! (examples/apps/settings/settings.gp with
//! crates/glidepane/examples/apps/settings.rs) driven through its flows.

#[path = "../examples/apps/settings.rs"]
#[allow(dead_code)]
mod settings;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    device: std::rc::Rc<std::cell::RefCell<settings::Device>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/settings/settings.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let device = settings::setup_shared(&mut ui);
        let mut app = App { ui, device, t: 0.0 };
        app.run(500.0);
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

    /// Box (x, y, w, h) of the last element whose text is `label` (the one on top).
    fn find(&self, label: &str) -> Option<[f64; 4]> {
        let d = self.ui.dump();
        let pos = d.rfind(&format!("\"text\":\"{label}\""))?;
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
        let b = self.find(label).unwrap_or_else(|| panic!("no {label:?}"));
        self.tap_at(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
    }

    fn text(&self, name: &str) -> String {
        self.ui.get(name).map(|v| v.text()).unwrap_or_default()
    }

    fn lint_free(&self, what: &str) {
        assert!(self.ui.lint().is_empty(), "{what}: {:?}", self.ui.lint());
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn a_secured_network_asks_for_its_password() {
    let mut app = App::new();
    assert!(app.find("Connected to Workshop").is_some());
    app.tap("Office 5G");
    assert_eq!(app.text("joining"), "1");

    // a wrong password, typed on the on-screen keyboard
    app.tap_at(200.0, 96.0);
    for _ in 0..8 {
        app.tap("q");
    }
    assert_eq!(app.text("pass"), "qqqqqqqq");
    assert!(app.find("••••••••").is_some(), "the password is drawn as dots");
    app.lint_free("join");
    assert_snapshot("app_settings_join", &app.draw(), ARCH);
    app.tap("Connect");
    app.run(settings::JOIN_MS + 300.0);
    assert!(app.find("Wrong password").is_some());
    assert_eq!(app.device.borrow().connected, Some(0), "still on the old network");

    // the right one
    app.tap_at(200.0, 96.0);
    app.ui.key("Ctrl+a");
    for c in settings::PASSWORD.chars() {
        app.tap(&c.to_string());
    }
    app.tap("Connect");
    app.run(settings::JOIN_MS + 300.0);
    assert_eq!(app.device.borrow().connected, Some(1));
    assert!(app.find("Connected to Office 5G").is_some());
    assert_eq!((app.text("joining").as_str(), app.text("pass").as_str()), ("-1", ""), "the password is not kept");
}

#[test]
fn open_network_cancel_and_wifi_off() {
    let mut app = App::new();
    app.tap("Guest");
    assert_eq!(app.text("joining"), "-1", "an open network needs no password");
    app.run(settings::JOIN_MS + 300.0);
    assert_eq!(app.device.borrow().connected, Some(2));

    app.tap("Warehouse");
    assert_eq!(app.text("joining"), "4");
    app.tap("Cancel");
    assert_eq!(app.text("joining"), "-1");
    assert_eq!(app.device.borrow().connected, Some(2));

    app.ui.set("wifi", false);
    app.run(300.0);
    assert!(app.find("Wi-Fi is off").is_some() && app.find("Guest").is_none());
}

#[test]
fn power_asks_first() {
    let mut app = App::new();
    app.tap("Power");
    app.lint_free("power");
    assert_snapshot("app_settings_power", &app.draw(), ARCH);
    app.tap("Restart");
    assert!(app.find("Restart?").is_some());
    app.run(500.0);
    assert_snapshot("app_settings_restart", &app.draw(), ARCH);
    app.tap("Cancel");
    app.run(500.0);
    assert_eq!(app.text("power_state"), "");
    app.tap("Restart");
    app.run(500.0);
    app.tap("Restart"); // the dialog's button is the one on top
    assert!(app.text("power_state").starts_with("Restarting"));
}

#[test]
fn wifi_in_three_themes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(500.0);
        app.lint_free(t);
        assert_snapshot(&format!("app_settings_{t}"), &app.draw(), ARCH);
    }
}
