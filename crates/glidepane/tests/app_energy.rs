//! The home energy monitor example app
//! (examples/apps/energy/energy.gp with crates/glidepane/examples/apps/energy.rs)
//! driven through a simulated day.

#[path = "../examples/apps/energy.rs"]
#[allow(dead_code)]
mod energy;

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

struct App {
    ui: Ui,
    home: std::rc::Rc<std::cell::RefCell<energy::Home>>,
    t: f64,
}

impl App {
    fn new() -> App {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps/energy/energy.gp");
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        let home = energy::setup_shared(&mut ui);
        let mut app = App { ui, home, t: 0.0 };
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

    /// Box (x, y, w, h) of the first element whose text is `label`.
    fn find(&self, label: &str) -> Option<[f64; 4]> {
        let d = self.ui.dump();
        let pos = d.find(&format!("\"text\":\"{label}\""))?;
        let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
        let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
        Some([v[0], v[1], v[2], v[3]])
    }

    fn tap(&mut self, label: &str) {
        let b = self.find(label).unwrap_or_else(|| panic!("no {label:?}"));
        let (x, y) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
        self.ui.pointer(x, y, true);
        self.run(50.0);
        self.ui.pointer(x, y, false);
        self.run(300.0);
    }

    fn draw(&self) -> Pixmap {
        let s = self.ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        pm
    }
}

#[test]
fn power_balances_through_the_day() {
    let mut app = App::new();
    let mut charged = false;
    let mut covered = false;
    // 11:00 to about 23:00: twelve home hours, 72 s of app time
    for _ in 0..72 {
        app.run(1000.0);
        let h = app.home.borrow();
        assert!((h.solar + h.grid - h.battery - h.house).abs() < 1e-9, "balance at {:.2} h", h.hour);
        assert!((0.0..=1.0).contains(&h.soc));
        assert!(h.battery.abs() <= energy::BATTERY_KW + 1e-9);
        charged |= h.battery > 0.5 && h.solar > h.house;
        covered |= h.battery < -0.5 && h.solar < 0.05;
    }
    let h = app.home.borrow();
    assert!(h.hour > 22.5, "{}", h.hour);
    assert!(charged, "the battery takes the midday surplus");
    assert!(covered, "the battery covers the evening");
    assert!(h.soc >= 0.1 - 1e-6, "Self use keeps its reserve: {}", h.soc);
    assert_eq!(h.solar_trend.len(), energy::TREND);
    drop(h);
    assert!(app.ui.lint().is_empty(), "{:?}", app.ui.lint());
    assert_snapshot("app_energy_evening", &app.draw(), ARCH);
}

#[test]
fn backup_keeps_the_reserve() {
    let mut app = App::new();
    app.tap("Backup");
    assert_eq!(app.home.borrow().mode, 1);
    assert!(app.find("Keeps 80 % for outages").is_some());
    app.run(72_000.0);
    let h = app.home.borrow();
    assert!(h.soc >= 0.8 - 0.02, "Backup keeps 80 %: {}", h.soc);
    drop(h);
    app.tap("Self use");
    assert_eq!(app.home.borrow().mode, 0);
}

#[test]
fn midday_in_three_themes() {
    for t in ["dark", "light", "contrast"] {
        let mut app = App::new();
        assert!(app.ui.set_theme(t, 0.0));
        app.run(6000.0);
        assert!(app.ui.lint().is_empty(), "{t}: {:?}", app.ui.lint());
        assert_snapshot(&format!("app_energy_{t}"), &app.draw(), ARCH);
    }
}
