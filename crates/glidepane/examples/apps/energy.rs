//! The home energy monitor: a simulated day behind
//! examples/apps/energy/energy.gp. Solar follows the sun from 06:00 to
//! 20:00 with passing clouds; the house has a base load with cooking
//! peaks. The battery takes the surplus and covers the home down to its
//! reserve (10 % in Self use, 80 % in Backup); the grid takes the rest.
//! Time runs 600 times faster than real time (an hour in six seconds) and
//! starts at 11:00. The figures are an example, not a measured house.

use glidepane::ui::Ui;
use std::cell::RefCell;
use std::rc::Rc;

/// Home seconds per real second.
pub const SPEED: f64 = 600.0;
/// Solar peak, kW.
pub const SOLAR_KW: f64 = 6.0;
/// Battery size, kWh, and its power limit, kW.
pub const BATTERY_KWH: f64 = 10.0;
pub const BATTERY_KW: f64 = 3.5;
/// The start of the day shown, hours.
pub const START_H: f64 = 11.0;
/// Trend points: one every 10 home minutes, six hours.
pub const TREND: usize = 36;

/// The house, its panels and its battery.
pub struct Home {
    /// Home time, hours since midnight.
    pub hour: f64,
    pub solar: f64,
    pub house: f64,
    /// Battery power, kW: > 0 charging.
    pub battery: f64,
    /// Grid power, kW: > 0 importing.
    pub grid: f64,
    /// Battery charge, 0..1.
    pub soc: f64,
    /// 0 Self use, 1 Backup.
    pub mode: i64,
    /// Today's energy, kWh.
    pub produced: f64,
    pub used: f64,
    pub imported: f64,
    pub exported: f64,
    pub solar_trend: Vec<f64>,
    pub house_trend: Vec<f64>,
    next_point: f64,
    noise: u64,
}

impl Home {
    pub fn new() -> Self {
        let mut h = Self {
            hour: START_H,
            solar: 0.0,
            house: 0.0,
            battery: 0.0,
            grid: 0.0,
            soc: 0.55,
            mode: 0,
            produced: 9.4,
            used: 7.1,
            imported: 2.3,
            exported: 1.2,
            solar_trend: vec![],
            house_trend: vec![],
            next_point: START_H,
            noise: 0x2545_f491,
        };
        // the six hours before the start, without noise
        for i in 0..TREND {
            let at = START_H - 6.0 + i as f64 / 6.0;
            h.solar_trend.push(Self::sun(at) * SOLAR_KW * 0.9);
            h.house_trend.push(Self::load(at));
        }
        h.next_point = START_H + 1.0 / 6.0;
        h
    }

    fn rand(&mut self) -> f64 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 7;
        self.noise ^= self.noise << 17;
        (self.noise % 1000) as f64 / 1000.0
    }

    /// The sun at `hour`, 0..1: up from 06:00 to 20:00.
    pub fn sun(hour: f64) -> f64 {
        let x = (hour - 6.0) / 14.0;
        if (0.0..=1.0).contains(&x) { (x * std::f64::consts::PI).sin().powf(1.5) } else { 0.0 }
    }

    /// The house's load at `hour`, kW: a base load, breakfast and dinner.
    pub fn load(hour: f64) -> f64 {
        let peak = |at: f64, kw: f64| kw * (-((hour - at) / 0.6).powi(2)).exp();
        0.45 + peak(7.5, 1.6) + peak(12.5, 1.0) + peak(19.0, 2.6)
    }

    /// The battery's reserve in this mode.
    pub fn reserve(&self) -> f64 {
        if self.mode == 0 { 0.1 } else { 0.8 }
    }

    /// `ms` of real time.
    pub fn step(&mut self, ms: f64) {
        let dh = ms / 1000.0 * SPEED / 3600.0;
        self.hour += dh;
        let cloud = 0.8 + 0.2 * self.rand();
        self.solar = Self::sun(self.hour) * SOLAR_KW * cloud;
        self.house = Self::load(self.hour) + 0.1 * self.rand();
        let surplus = self.solar - self.house;
        let room = (1.0 - self.soc) * BATTERY_KWH / dh;
        let left = (self.soc - self.reserve()).max(0.0) * BATTERY_KWH / dh;
        self.battery = if surplus > 0.0 {
            surplus.min(BATTERY_KW).min(room)
        } else if self.soc < self.reserve() {
            // Backup refills its reserve from the grid, slowly
            (1.0f64).min(room)
        } else {
            -(-surplus).min(BATTERY_KW).min(left)
        };
        self.grid = self.house + self.battery - self.solar;
        self.soc = (self.soc + self.battery * dh / BATTERY_KWH).clamp(0.0, 1.0);
        self.produced += self.solar * dh;
        self.used += self.house * dh;
        self.imported += self.grid.max(0.0) * dh;
        self.exported += (-self.grid).max(0.0) * dh;
        if self.hour >= self.next_point {
            self.next_point += 1.0 / 6.0;
            self.solar_trend.push(self.solar);
            self.house_trend.push(self.house);
            let n = self.solar_trend.len().saturating_sub(TREND);
            self.solar_trend.drain(..n);
            self.house_trend.drain(..n);
        }
    }

    pub fn show(&self, ui: &mut Ui) {
        let m = (self.hour * 60.0) as i64;
        ui.set("clock", format!("{:02}:{:02}", m / 60 % 24, m % 60));
        for (k, v) in [
            ("solar", self.solar),
            ("house", self.house),
            ("battery", self.battery),
            ("grid", self.grid),
            ("soc", self.soc),
            ("produced", self.produced),
            ("used", self.used),
            ("imported", self.imported),
            ("exported", self.exported),
        ] {
            ui.set(k, v);
        }
        ui.set("solar_trend", self.solar_trend.clone());
        ui.set("house_trend", self.house_trend.clone());
    }
}

impl Default for Home {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: the home every 100 ms and the battery mode.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the home for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Home>> {
    let h = Rc::new(RefCell::new(Home::new()));
    h.borrow_mut().step(0.0);
    h.borrow().show(ui);
    let m = h.clone();
    ui.every(100.0, move |ui, _| {
        let mut h = m.borrow_mut();
        h.step(100.0);
        h.show(ui);
    });
    let m = h.clone();
    ui.on("mode_changed", move |ui| {
        let mode = ui.get("mode").map(|v| v.num() as i64).unwrap_or(0);
        m.borrow_mut().mode = mode;
    });
    h
}
