//! phase-4/01g: the HMI controls of the kit (examples/guide/kit-hmi.gp):
//! Stepper, TimePicker, DatePicker (month ends, leap years), SideNav,
//! StatusLamp, Spinner, AlarmBanner and AlarmList.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::{Ui, Value};
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load() -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/kit-hmi.gp");
    let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(2000.0);
    ui
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

fn click(ui: &mut Ui, x: f64, y: f64) {
    ui.pointer(x, y, true);
    ui.pointer(x, y, false);
    ui.frame(2000.0);
}

fn num(ui: &Ui, name: &str) -> f64 {
    ui.get(name).map(|v| v.num()).unwrap_or(f64::NAN)
}

#[test]
fn stepper_steps_stops_at_its_ends_and_takes_keys() {
    let mut ui = load();
    click(&mut ui, 384.0, 111.0); // +
    assert_eq!(num(&ui, "speed"), 1300.0);
    click(&mut ui, 224.0, 111.0); // -
    click(&mut ui, 224.0, 111.0);
    assert_eq!(num(&ui, "speed"), 1100.0);
    click(&mut ui, 300.0, 111.0); // the value: focus
    ui.key("End");
    assert_eq!(num(&ui, "speed"), 3000.0);
    ui.key("ArrowUp");
    assert_eq!(num(&ui, "speed"), 3000.0, "no step past max");
    click(&mut ui, 384.0, 111.0); // + is disabled at max
    assert_eq!(num(&ui, "speed"), 3000.0);
    ui.key("Home");
    ui.key("ArrowRight");
    assert_eq!(num(&ui, "speed"), 100.0);
}

#[test]
fn time_picker_wraps_hours_and_minutes() {
    let mut ui = load(); // 07:30, steps of 15 minutes
    click(&mut ui, 256.0, 190.0); // hour up
    assert_eq!(num(&ui, "start"), 8.0 * 60.0 + 30.0);
    click(&mut ui, 352.0, 190.0); // minute up
    click(&mut ui, 352.0, 190.0);
    assert_eq!(num(&ui, "start"), 8.0 * 60.0, "minutes wrap within the hour");
    ui.set("start", 15.0);
    click(&mut ui, 256.0, 272.0); // hour down from 00
    assert_eq!(num(&ui, "start"), 23.0 * 60.0 + 15.0);
    click(&mut ui, 352.0, 272.0); // minute down
    click(&mut ui, 352.0, 272.0);
    assert_eq!(num(&ui, "start"), 23.0 * 60.0 + 45.0);
}

/// DatePicker at 424, 152: day, month and year buttons, up (y 190) and down (y 272).
fn date_after(ui: &mut Ui, from: f64, col: f64, up: bool) -> f64 {
    ui.set("day", from);
    ui.frame(2000.0);
    click(ui, col, if up { 190.0 } else { 272.0 });
    num(ui, "day")
}

#[test]
fn date_picker_handles_month_ends_and_leap_years() {
    let mut ui = load();
    let (day, month, year) = (468.0, 552.0, 648.0);
    assert_eq!(date_after(&mut ui, 20261212.0, day, true), 20261213.0);
    assert_eq!(date_after(&mut ui, 20260228.0, day, true), 20260201.0, "days wrap in the month");
    assert_eq!(date_after(&mut ui, 20240228.0, day, true), 20240229.0, "2024 is a leap year");
    assert_eq!(date_after(&mut ui, 20260301.0, day, false), 20260331.0);
    assert_eq!(date_after(&mut ui, 20261212.0, month, true), 20270112.0, "December to January of the next year");
    assert_eq!(date_after(&mut ui, 20250131.0, month, true), 20250228.0);
    assert_eq!(date_after(&mut ui, 20240131.0, month, true), 20240229.0);
    assert_eq!(date_after(&mut ui, 20270115.0, month, false), 20261215.0);
    assert_eq!(date_after(&mut ui, 20251231.0, month, false), 20251130.0);
    assert_eq!(date_after(&mut ui, 20240229.0, year, true), 20250228.0);
    assert_eq!(date_after(&mut ui, 20250228.0, year, false), 20240228.0);
    assert_eq!(date_after(&mut ui, 21000301.0, day, true), 21000302.0);
    assert!(ui.dump().contains("\"text\":\"Mar\""));
}

#[test]
fn navigation_alarms_and_motion() {
    let mut ui = load();
    click(&mut ui, 90.0, 178.0); // Alarms
    assert_eq!(num(&ui, "page"), 2.0);
    assert!(ui.dump().contains("\"text\":\"Acknowledge\""));
    click(&mut ui, 712.0, 26.0);
    assert_eq!(ui.get("banner"), Some(Value::Bool(false)));
    ui.frame(3000.0);
    assert!(!ui.dump().contains("\"text\":\"Acknowledge\""), "the banner is gone");
    click(&mut ui, 727.0, 335.0); // Ack on the first alarm
    assert_eq!(ui.take_events(), vec!["ack".to_string()]);
    // the spinner turns and the unacknowledged alarm blinks
    let at = |ui: &mut Ui, t: f64| {
        ui.frame(t);
        let p = draw(ui);
        // the spinner's top-right quarter (595, 72, 24 x 24) and the lamp's centre
        (
            (607..619).flat_map(|x| (72..84).map(move |y| (x, y))).map(|(x, y)| p.pixel(x, y)[1] as u64).sum::<u64>(),
            p.pixel(229, 335),
        )
    };
    let (a, la) = at(&mut ui, 4000.0);
    let (b, lb) = at(&mut ui, 4700.0); // half a turn later, and the lamp's other half
    assert_ne!(a, b, "the spinner turns");
    assert_ne!(la, lb, "the alarm lamp blinks");
}

#[test]
fn hmi_in_three_themes() {
    let mut ui = load();
    for t in ["dark", "light", "contrast"] {
        assert!(ui.set_theme(t, 0.0));
        ui.frame(2000.0);
        assert!(ui.lint().is_empty(), "{t}: {:?}", ui.lint());
        assert_snapshot(&format!("hmi_{t}"), &draw(&ui), ARCH);
    }
}
