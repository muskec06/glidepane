//! The EV charging station (phase-4/01m): a simulated cable, car and power
//! module behind examples/apps/charger/charger.gp. Time on the station runs
//! 60 times faster than real time, so a charge takes about a minute. A car
//! is plugged in 2 s after start and unplugged 20 s after a charge ends.

use glidepane::ui::Ui;
use std::cell::RefCell;
use std::rc::Rc;

/// Station seconds per real second.
pub const SPEED: f64 = 60.0;
/// Battery size, kWh.
pub const BATTERY: f64 = 64.0;
/// The station's power limit, kW.
pub const MAX_KW: f64 = 50.0;
/// Example tariff per kWh (not an operator's price).
pub const TARIFF: f64 = 0.39;
/// A car arrives this long after start, real ms (`None`: never by itself).
pub const PLUG_MS: f64 = 2000.0;
/// The cable is unplugged this long after a charge ends, real ms.
pub const UNPLUG_MS: f64 = 20000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Idle,
    Plugged,
    Charging,
    Done,
    Fault,
}

/// The station.
pub struct Charger {
    pub state: State,
    /// Battery charge, %.
    pub soc: f64,
    pub power: f64,
    /// Energy this session, kWh.
    pub energy: f64,
    /// Station seconds of this session.
    pub secs: f64,
    /// Real app time, ms.
    pub t: f64,
    /// When a car plugs in by itself (real ms), if it will.
    pub plug_at: Option<f64>,
    /// A fault to raise on the next tick: title and text.
    pub fault: Option<(String, String)>,
    ended_at: f64,
    noise: u64,
}

impl Charger {
    pub fn new() -> Self {
        Self {
            state: State::Idle,
            soc: 0.0,
            power: 0.0,
            energy: 0.0,
            secs: 0.0,
            t: 0.0,
            plug_at: Some(PLUG_MS),
            fault: None,
            ended_at: 0.0,
            noise: 0x9e37_79b9,
        }
    }

    /// A car with `soc` % plugs in.
    pub fn plug(&mut self, soc: f64) {
        *self = Self { soc, state: State::Plugged, t: self.t, plug_at: None, ..Self::new() };
    }

    fn rand(&mut self) -> f64 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 7;
        self.noise ^= self.noise << 17;
        (self.noise % 1000) as f64 / 1000.0 - 0.5
    }

    /// What the car accepts at its charge: full power to 50 %, then less.
    fn accepts(soc: f64) -> f64 {
        if soc < 50.0 { MAX_KW } else { MAX_KW - (soc - 50.0) / 50.0 * 38.0 }
    }

    fn hm(secs: f64) -> String {
        let m = (secs / 60.0) as i64;
        format!("{}:{:02}", m / 60, m % 60)
    }

    fn end(&mut self, why: &str, ui: &mut Ui) {
        self.state = State::Done;
        self.power = 0.0;
        self.ended_at = self.t;
        ui.set("ended", why);
    }

    fn step(&mut self, ui: &mut Ui) {
        self.t += 100.0;
        if self.plug_at.is_some_and(|at| self.t >= at) {
            self.plug(22.0);
        }
        if let Some((title, text)) = self.fault.take()
            && self.state != State::Idle
        {
            self.state = State::Fault;
            self.power = 0.0;
            ui.set("fault_title", title);
            ui.set("fault_text", text);
        }
        match self.state {
            State::Charging => {
                let dt = 0.1 * SPEED;
                let want = Self::accepts(self.soc) + self.rand() * 0.6;
                self.power += (want - self.power) * 0.25;
                let kwh = self.power * dt / 3600.0;
                self.energy += kwh;
                self.soc = (self.soc + kwh / BATTERY * 100.0).min(100.0);
                self.secs += dt;
                let target = Self::target(ui);
                if self.soc >= target {
                    self.end(&format!("Battery at {target:.0} %"), ui);
                }
            }
            State::Done if self.t - self.ended_at >= UNPLUG_MS => {
                *self = Self { t: self.t, plug_at: None, ..Self::new() }
            }
            _ => {}
        }
        self.show(ui);
    }

    fn target(ui: &Ui) -> f64 {
        [80.0, 90.0, 100.0][(ui.get("limit").map_or(0.0, |v| v.num()) as usize).min(2)]
    }

    /// Station minutes left to `target` %, roughly.
    fn minutes_left(&self, target: f64) -> f64 {
        let (mut soc, mut s) = (self.soc, 0.0);
        while soc < target {
            soc += Self::accepts(soc) * 60.0 / 3600.0 / BATTERY * 100.0;
            s += 60.0;
        }
        s / 60.0
    }

    fn show(&self, ui: &mut Ui) {
        let state = match self.state {
            State::Idle => "idle",
            State::Plugged => "plugged",
            State::Charging => "charging",
            State::Done => "done",
            State::Fault => "fault",
        };
        let now = 14.0 * 60.0 + self.t * SPEED / 60000.0;
        ui.set("state", state);
        ui.set("clock", format!("{:02}:{:02}", (now / 60.0) as i64 % 24, now as i64 % 60));
        ui.set("soc", self.soc);
        ui.set("power", self.power);
        ui.set("energy", self.energy);
        ui.set("elapsed", Self::hm(self.secs));
        ui.set("cost", format!("{:.2}", self.energy * TARIFF));
        ui.set("tariff", format!("{TARIFF:.2}"));
        ui.set("max_power", MAX_KW);
        if self.state == State::Charging {
            let left = self.minutes_left(Self::target(ui));
            let at = now + left;
            ui.set(
                "eta",
                format!("Ready about {:02}:{:02} (in {left:.0} min)", (at / 60.0) as i64 % 24, at as i64 % 60),
            );
        }
    }
}

impl Default for Charger {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: the station every 100 ms and the screen's events.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the station for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Charger>> {
    let c = Rc::new(RefCell::new(Charger::new()));
    c.borrow().show(ui);
    let m = c.clone();
    ui.every(100.0, move |ui, _| m.borrow_mut().step(ui));
    let m = c.clone();
    ui.on("start", move |ui| {
        let mut c = m.borrow_mut();
        if c.state == State::Plugged && c.soc < Charger::target(ui) {
            c.state = State::Charging;
            c.show(ui);
        }
    });
    let m = c.clone();
    ui.on("stop", move |ui| {
        let mut c = m.borrow_mut();
        if c.state == State::Charging {
            c.end("Stopped by you", ui);
            c.show(ui);
        }
    });
    let m = c.clone();
    ui.on("retry", move |ui| {
        let mut c = m.borrow_mut();
        if c.state == State::Fault {
            c.state = State::Plugged;
            c.show(ui);
        }
    });
    c
}
