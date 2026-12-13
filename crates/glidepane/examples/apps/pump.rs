//! The app side of examples/apps/pump/pump.gp: a simulated feed pump.
//!
//! Every 100 ms the pump moves toward its speed (Auto: the speed that gives
//! the setpoint; Manual: the screen's `speed`), pressure and flow follow,
//! the motor warms up. Over 6.2 bar for a second trips the pump and raises
//! an alarm; Reset is possible once the alarm is acknowledged. The trend
//! gets a sample every second. A real app reads its device here instead.

use glidepane::ui::{Ui, Value};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Running,
    Stopped,
    Tripped,
}

struct Alarm {
    severity: &'static str,
    time: String,
    text: String,
    acked: bool,
}

pub struct Pump {
    pub state: State,
    pub speed: f64,
    pub pressure: f64,
    pub flow: f64,
    pub motor: f64,
    pub setpoint: f64,
    over_ms: f64,
    hot: bool,
    trend: VecDeque<f64>,
    alarms: Vec<Alarm>,
    seed: u64,
    t: f64,
}

/// Seconds since midnight when the app starts: 14:00.
const START_S: f64 = 14.0 * 3600.0;
const HIGH: f64 = 6.2;

impl Pump {
    fn new() -> Self {
        let mut p = Pump {
            state: State::Running,
            speed: (4.5f64 / 7.5).sqrt(),
            pressure: 4.5,
            flow: 0.0,
            motor: 52.0,
            setpoint: 4.5,
            over_ms: 0.0,
            hot: false,
            trend: VecDeque::new(),
            alarms: vec![],
            seed: 0x2545_f491_4f6c_dd1d,
            t: 0.0,
        };
        p.flow = 60.0 * p.speed;
        // the last minute before the screen started
        for i in 0..60 {
            let n = p.noise() * 0.06;
            p.trend.push_back(4.5 + 0.08 * (i as f64 / 6.0).sin() + n);
        }
        p.log("ok", "Pump started", 13 * 60 + 40, true);
        p.log("warn", "Suction filter dirty", 13 * 60 + 58, true);
        p
    }

    /// A deterministic -1..1 noise (same pictures and tests every run).
    fn noise(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % 2001) as f64 / 1000.0 - 1.0
    }

    fn clock(&self) -> String {
        let s = (START_S + self.t / 1000.0) as u64;
        format!("{:02}:{:02}", s / 3600 % 24, s / 60 % 60)
    }

    fn log(&mut self, severity: &'static str, text: &str, minute: u64, acked: bool) {
        let time = format!("{:02}:{:02}", minute / 60, minute % 60);
        self.alarms.insert(0, Alarm { severity, time, text: text.into(), acked });
    }

    fn now_minute(&self) -> u64 {
        (START_S + self.t / 1000.0) as u64 / 60
    }

    fn open(&self) -> usize {
        self.alarms.iter().filter(|a| !a.acked && a.severity != "ok").count()
    }

    /// One 100 ms step; `manual`: the screen's speed in Manual mode.
    fn step(&mut self, manual: Option<f64>) {
        let dt = 0.1;
        self.t += 100.0;
        let target = match (self.state, manual) {
            (State::Running, Some(s)) => s.clamp(0.0, 1.0),
            (State::Running, None) => (self.setpoint / 7.5).sqrt(),
            _ => 0.0,
        };
        self.speed += (target - self.speed) * (dt / 1.5);
        let (n1, n2) = (self.noise(), self.noise());
        self.pressure = (7.5 * self.speed * self.speed + n1 * 0.03).max(0.0);
        self.flow = (60.0 * self.speed + n2 * 0.4).max(0.0);
        let warm = 30.0 + 45.0 * self.speed * self.speed;
        self.motor += (warm - self.motor) * (dt / 60.0);
        if self.state == State::Running && self.pressure > HIGH {
            self.over_ms += 100.0;
            if self.over_ms >= 1000.0 {
                self.state = State::Tripped;
                let m = self.now_minute();
                self.log("alarm", "High discharge pressure: pump tripped", m, false);
            }
        } else {
            self.over_ms = 0.0;
        }
        if self.motor > 75.0 && !self.hot {
            self.hot = true;
            let m = self.now_minute();
            self.log("warn", "Motor temperature high", m, false);
        }
        if self.t % 1000.0 < 1.0 {
            self.trend.push_back(self.pressure);
            if self.trend.len() > 60 {
                self.trend.pop_front();
            }
        }
    }

    /// Everything the screen shows.
    fn show(&self, ui: &mut Ui) {
        let state = match self.state {
            State::Running => "running",
            State::Stopped => "stopped",
            State::Tripped => "tripped",
        };
        ui.set("clock", self.clock());
        ui.set("state", state);
        ui.set("pressure", self.pressure);
        ui.set("flow", self.flow);
        ui.set("motor", self.motor);
        ui.set("setpoint", self.setpoint);
        ui.set("trend", self.trend.iter().copied().collect::<Vec<f64>>());
        let rows: Vec<Value> = self
            .alarms
            .iter()
            .map(|a| {
                let row: Vec<Value> = vec![
                    a.severity.into(),
                    a.time.as_str().into(),
                    a.text.as_str().into(),
                    if a.acked { "acked" } else { "open" }.into(),
                ];
                row.into()
            })
            .collect();
        ui.set("alarms", rows);
        ui.set("open_alarms", self.open() as i64);
        let banner = self.alarms.iter().find(|a| !a.acked && a.severity == "alarm").map_or("", |a| a.text.as_str());
        ui.set("banner", banner);
        ui.set("can_start", self.state == State::Stopped);
    }
}

/// The app: the simulation every 100 ms and the screen's events.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the pump for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Pump>> {
    let pump = Rc::new(RefCell::new(Pump::new()));
    pump.borrow().show(ui);
    let p = pump.clone();
    ui.every(100.0, move |ui, _| {
        let manual = (ui.get("mode").map(|v| v.num()) == Some(1.0)).then(|| ui.get("speed").map_or(0.0, |v| v.num()));
        let mut p = p.borrow_mut();
        p.step(manual);
        p.show(ui);
    });
    let p = pump.clone();
    ui.on("start", move |ui| {
        let mut p = p.borrow_mut();
        if p.state == State::Stopped {
            p.state = State::Running;
            let m = p.now_minute();
            p.log("ok", "Pump started", m, true);
            p.show(ui);
        }
    });
    let p = pump.clone();
    ui.on("stop", move |ui| {
        let mut p = p.borrow_mut();
        if p.state == State::Running {
            p.state = State::Stopped;
            let m = p.now_minute();
            p.log("ok", "Pump stopped by the operator", m, true);
            p.show(ui);
        }
    });
    let p = pump.clone();
    ui.on("ack", move |ui| {
        let i = ui.get("acked").map_or(-1.0, |v| v.num());
        let mut p = p.borrow_mut();
        if i >= 0.0
            && let Some(a) = p.alarms.get_mut(i as usize)
        {
            a.acked = true;
        }
        p.show(ui);
    });
    let p = pump.clone();
    ui.on("ack_banner", move |ui| {
        let mut p = p.borrow_mut();
        if let Some(a) = p.alarms.iter_mut().find(|a| !a.acked && a.severity == "alarm") {
            a.acked = true;
        }
        p.show(ui);
    });
    let p = pump.clone();
    ui.on("reset", move |ui| {
        let mut p = p.borrow_mut();
        if p.state == State::Tripped && p.open() == 0 {
            p.state = State::Stopped;
            p.show(ui);
        }
    });
    let p = pump.clone();
    ui.on("apply", move |ui| {
        let entry = ui.get("entry").map(|v| v.text()).unwrap_or_default();
        if entry.is_empty() {
            ui.set("editing", false);
            ui.set("entry_error", "");
            return;
        }
        match entry.parse::<f64>() {
            Ok(v) if (1.0..=6.0).contains(&v) => {
                let mut p = p.borrow_mut();
                p.setpoint = (v * 10.0).round() / 10.0;
                p.show(ui);
                ui.set("editing", false);
                ui.set("entry_error", "");
            }
            _ => {
                ui.set("entry_error", "Enter a value from 1.0 to 6.0 bar");
            }
        }
    });
    pump
}
