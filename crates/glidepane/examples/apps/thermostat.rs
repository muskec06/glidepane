//! The thermostat and home panel (phase-4/01n): a simulated room, weather and
//! week clock behind examples/apps/thermostat/thermostat.gp. The clock runs
//! 60 times faster than real time (a minute a second) and starts on
//! Wednesday at 08:28:30, shortly before the Leave period.

use glidepane::ui::{Ui, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// Clock seconds per real second.
pub const SPEED: f64 = 60.0;
/// The clock at start: minutes since Monday 00:00 (Wednesday 08:28:30).
pub const START: f64 = 2.0 * 1440.0 + 8.0 * 60.0 + 28.5;
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const PERIODS: [&str; 4] = ["Wake", "Leave", "Return", "Sleep"];

/// The house.
pub struct Thermostat {
    /// Minutes since Monday 00:00.
    pub minute: f64,
    pub room: f64,
    pub humidity: f64,
    /// Per day: start minute and °C of each period.
    pub schedule: [[f64; 8]; 7],
    /// The target was set by hand; it holds until the next period.
    pub held: bool,
    /// "heating", "cooling" or "idle".
    pub action: &'static str,
    period: Option<(usize, usize)>,
}

impl Thermostat {
    pub fn new() -> Self {
        let week = [390.0, 21.0, 510.0, 17.0, 1050.0, 21.0, 1350.0, 18.0];
        let weekend = [480.0, 21.5, 660.0, 20.5, 840.0, 21.5, 1380.0, 18.0];
        let mut schedule = [week; 7];
        schedule[5] = weekend;
        schedule[6] = weekend;
        Self { minute: START, room: 20.4, humidity: 46.0, schedule, held: false, action: "idle", period: None }
    }

    /// The day and period in force at `minute`.
    fn period_at(&self, minute: f64) -> (usize, usize) {
        let m = minute.rem_euclid(7.0 * 1440.0);
        let (day, t) = ((m / 1440.0) as usize, m % 1440.0);
        // the last period that started today, else yesterday's last one
        let row = self.schedule[day];
        match (0..4).filter(|&p| row[p * 2] <= t).max_by(|&a, &b| row[a * 2].total_cmp(&row[b * 2])) {
            Some(p) => (day, p),
            None => {
                let y = (day + 6) % 7;
                let r = self.schedule[y];
                (y, (0..4).max_by(|&a, &b| r[a * 2].total_cmp(&r[b * 2])).unwrap_or(3))
            }
        }
    }

    /// The next period start after now: (day, period, minutes from now).
    fn next_change(&self) -> (usize, usize, f64) {
        let now = self.minute.rem_euclid(7.0 * 1440.0);
        let mut best = (0, 0, f64::MAX);
        for (d, row) in self.schedule.iter().enumerate() {
            for p in 0..4 {
                let ahead = (d as f64 * 1440.0 + row[p * 2] - now).rem_euclid(7.0 * 1440.0);
                if ahead > 0.0 && ahead < best.2 {
                    best = (d, p, ahead);
                }
            }
        }
        best
    }

    pub fn outdoor(&self) -> f64 {
        let h = self.minute % 1440.0 / 60.0;
        7.0 + 4.0 * ((h - 9.0) / 24.0 * std::f64::consts::TAU).sin()
    }

    fn hm(m: f64) -> String {
        let m = m as i64;
        format!("{:02}:{:02}", m / 60 % 24, m % 60)
    }

    fn step(&mut self, ui: &mut Ui) {
        let dt = 0.1 * SPEED / 60.0; // clock minutes per tick
        self.minute += dt;
        let now = self.period_at(self.minute);
        if self.period != Some(now) {
            if self.period.is_some() || !self.held {
                self.held = false;
                ui.set("target", self.schedule[now.0][now.1 * 2 + 1]);
            }
            self.period = Some(now);
        }
        let target = ui.get("target").map_or(21.0, |v| v.num());
        let mode = ui.get("mode").map_or(0.0, |v| v.num()) as i64;
        let (heat, cool) = (mode == 0 || mode == 2, mode == 1 || mode == 2);
        self.action = match self.action {
            "heating" if heat && self.room < target + 0.2 => "heating",
            "cooling" if cool && self.room > target - 0.2 => "cooling",
            _ if heat && self.room < target - 0.2 => "heating",
            _ if cool && self.room > target + 0.2 => "cooling",
            _ => "idle",
        };
        let drive = match self.action {
            "heating" => 0.08,
            "cooling" => -0.06,
            _ => 0.0,
        };
        self.room += (drive - (self.room - self.outdoor()) * 0.002) * dt;
        self.humidity = 46.0 + 3.0 * (self.minute / 300.0).sin();
        self.show(ui);
    }

    fn show(&self, ui: &mut Ui) {
        let m = self.minute.rem_euclid(7.0 * 1440.0);
        ui.set("clock", Self::hm(m % 1440.0));
        ui.set("today", DAYS[(m / 1440.0) as usize]);
        ui.set("room", self.room);
        ui.set("humidity", self.humidity);
        ui.set("outdoor", self.outdoor());
        ui.set("action", self.action);
        ui.set("held", self.held);
        let rows: Vec<Value> = self.schedule.iter().map(|r| r.to_vec().into()).collect();
        ui.set("schedule", rows);
        let (d, p, _) = self.next_change();
        let (at, temp) = (self.schedule[d][p * 2], self.schedule[d][p * 2 + 1]);
        let day = if d == (m / 1440.0) as usize { String::new() } else { format!("{} ", &DAYS[d][..3]) };
        let next = if self.held {
            let target = ui.get("target").map_or(0.0, |v| v.num());
            format!("Holding {target:.1} °C until {day}{}", Self::hm(at))
        } else {
            format!("Next: {} at {day}{}, {temp:.1} °C", PERIODS[p], Self::hm(at))
        };
        ui.set("next", next);
    }

    fn edited(ui: &Ui) -> (usize, usize) {
        let g = |n: &str| ui.get(n).map_or(0.0, |v| v.num()) as usize;
        (g("day").min(6), g("period").min(3))
    }
}

impl Default for Thermostat {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: the house every 100 ms and the screen's events.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the house for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Thermostat>> {
    let h = Rc::new(RefCell::new(Thermostat::new()));
    let (d, p) = h.borrow().period_at(START);
    ui.set("target", h.borrow().schedule[d][p * 2 + 1]);
    ui.set("day", (START / 1440.0) as i64);
    h.borrow_mut().period = Some((d, p));
    h.borrow().show(ui);
    let m = h.clone();
    ui.every(100.0, move |ui, _| m.borrow_mut().step(ui));
    let m = h.clone();
    ui.on("adjust", move |ui| {
        let mut h = m.borrow_mut();
        h.held = true;
        h.show(ui);
    });
    let m = h.clone();
    ui.on("resume", move |ui| {
        let mut h = m.borrow_mut();
        h.held = false;
        let (d, p) = h.period_at(h.minute);
        ui.set("target", h.schedule[d][p * 2 + 1]);
        h.show(ui);
    });
    let m = h.clone();
    ui.on("set_time", move |ui| {
        let (d, p) = Thermostat::edited(ui);
        let mut h = m.borrow_mut();
        h.schedule[d][p * 2] = ui.get("edit_time").map_or(0.0, |v| v.num()).clamp(0.0, 1439.0);
        h.show(ui);
    });
    let m = h.clone();
    ui.on("set_temp", move |ui| {
        let (d, p) = Thermostat::edited(ui);
        let mut h = m.borrow_mut();
        h.schedule[d][p * 2 + 1] = ui.get("edit_temp").map_or(21.0, |v| v.num()).clamp(10.0, 30.0);
        h.show(ui);
    });
    let m = h.clone();
    ui.on("copy_all", move |ui| {
        let (d, _) = Thermostat::edited(ui);
        let mut h = m.borrow_mut();
        let row = h.schedule[d];
        h.schedule = [row; 7];
        h.show(ui);
    });
    h
}
