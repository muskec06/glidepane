//! phase-4/01l: the coffee kiosk example app (examples/apps/kiosk/kiosk.gp
//! with crates/glidepane/examples/apps/kiosk.rs) driven through its flows.

#[path = "../examples/apps/kiosk.rs"]
#[allow(dead_code)]
mod kiosk;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    kiosk: std::rc::Rc<std::cell::RefCell<kiosk::Kiosk>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/kiosk/kiosk.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let kiosk = kiosk::setup_shared(&mut ui);
        let mut app = App { ui, kiosk, t: 0.0 };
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

    fn water(&self) -> f64 {
        self.kiosk.borrow().water
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn order_brew_and_back_to_the_menu() {
    let mut app = App::new();
    app.tap("Hot chocolate");
    assert_eq!(app.text("page"), "menu", "a sold-out drink cannot be chosen");
    app.tap("Cappuccino");
    assert_eq!(app.text("page"), "detail");
    app.tap("Large");
    app.plus("Cups");
    app.plus("Sugar");
    assert_eq!((app.text("size"), app.text("cups"), app.text("sugar")), ("2".into(), "2".into(), "1".into()));
    assert!(app.find("€8.00", 0).is_some(), "3.20 x 1.25 x 2 cups");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_kiosk_detail", &app.draw(), ARCH);

    app.tap("Brew 2 cups");
    assert_eq!(app.text("page"), "brewing");
    assert!((app.water() - 0.8).abs() < 1e-9, "two large cups use 0.8 L");
    app.run(kiosk::BREW_MS);
    assert!(app.text("progress").parse::<f64>().unwrap() > 0.4);
    assert_eq!(app.text("step"), "Heating the water");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_kiosk_brewing", &app.draw(), ARCH);

    app.run(kiosk::BREW_MS + 200.0);
    assert_eq!(app.text("page"), "done");
    assert!(app.find("Enjoy your Cappuccino", 0).is_some());
    app.run(3000.0);
    assert!(app.find("Back to the menu in 5 s", 0).is_some(), "countdown");
    app.run(kiosk::DONE_MS - 3000.0 + 200.0);
    assert_eq!(app.text("page"), "menu", "back to the menu after the drink");
}

#[test]
fn out_of_water_shows_an_error() {
    let mut app = App::new();
    app.kiosk.borrow_mut().water = 0.2;
    app.tap("Espresso");
    app.tap("Brew");
    assert_eq!(app.text("page"), "error");
    assert_eq!(app.text("error_title"), "Out of water");
    assert!((app.water() - 0.2).abs() < 1e-9, "no water used");
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_kiosk_error", &app.draw(), ARCH);
    app.tap("Back to the menu");
    assert_eq!(app.text("page"), "menu");
}

#[test]
fn idle_detail_page_and_cancel_return_to_the_menu() {
    let mut app = App::new();
    app.tap("Latte");
    app.run(kiosk::IDLE_MS - 5000.0);
    app.tap("Small");
    app.run(kiosk::IDLE_MS - 5000.0);
    assert_eq!(app.text("page"), "detail", "a touch restarts the idle time");
    app.run(6000.0);
    assert_eq!(app.text("page"), "menu", "30 s untouched");

    app.tap("Tea");
    app.tap("Brew");
    assert_eq!(app.text("page"), "brewing");
    app.hold("Cancel", 400.0);
    assert_eq!(app.text("page"), "brewing", "a short press does not cancel");
    app.hold("Cancel", 1200.0);
    assert_eq!(app.text("page"), "menu");
    assert!(app.kiosk.borrow().brew.is_none());
}

#[test]
fn menu_in_three_themes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(500.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_kiosk_{t}"), &app.draw(), ARCH);
    }
}
