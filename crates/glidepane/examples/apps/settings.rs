//! Device settings: simulated Wi-Fi networks and a power menu behind
//! examples/apps/settings/settings.gp. Networks are found a moment after
//! Wi-Fi goes on; joining takes 1.5 s, and a secured network accepts the
//! password `glidepane`. Restart and power off only say what a device
//! would do: this example never touches the machine.

use glidepane::ui::{Ui, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// Joining takes this long, real ms.
pub const JOIN_MS: f64 = 1500.0;
/// The password every secured network accepts.
pub const PASSWORD: &str = "glidepane";
/// (name, secured, strength 0..3)
pub const NETWORKS: [(&str, bool, u8); 6] = [
    ("Workshop", true, 3),
    ("Office 5G", true, 2),
    ("Guest", false, 2),
    ("Printer-Setup", false, 1),
    ("Warehouse", true, 1),
    ("Neighbour", true, 0),
];

/// The settings side of the device.
pub struct Device {
    pub connected: Option<usize>,
    /// The network being joined and when it is done, real ms.
    pub join: Option<(usize, f64)>,
    pub wifi: bool,
    pub t: f64,
}

impl Device {
    pub fn new() -> Self {
        Self { connected: Some(0), join: None, wifi: true, t: 0.0 }
    }

    fn show(&self, ui: &mut Ui) {
        let list: Vec<Value> = if self.wifi {
            NETWORKS
                .iter()
                .map(|(n, s, k)| {
                    Value::from(vec![
                        Value::from(*n),
                        Value::from(if *s { "1" } else { "0" }),
                        Value::from(k.to_string()),
                    ])
                })
                .collect()
        } else {
            vec![]
        };
        ui.set("networks", Value::from(list));
        ui.set("connected", self.connected.map_or("", |i| NETWORKS[i].0));
        ui.set("connecting", self.join.is_some());
    }

    /// Starts joining network `i`; a password was given for a secured one.
    fn start(&mut self, i: usize) {
        self.join = Some((i, self.t + JOIN_MS));
    }
}

impl Default for Device {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: joins networks and answers the power menu.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the device for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Device>> {
    let d = Rc::new(RefCell::new(Device::new()));
    d.borrow().show(ui);
    let m = d.clone();
    ui.every(100.0, move |ui, t| {
        let mut d = m.borrow_mut();
        d.t = t;
        let wifi = ui.get("wifi").is_some_and(|v| v.truthy());
        if wifi != d.wifi {
            d.wifi = wifi;
            d.join = None;
            d.connected = wifi.then_some(0);
            d.show(ui);
        }
        if let Some((i, at)) = d.join
            && t >= at
        {
            d.join = None;
            let pass = ui.get("pass").map(|v| v.text()).unwrap_or_default();
            if NETWORKS[i].1 && pass != PASSWORD {
                ui.set("join_error", "Wrong password");
            } else {
                d.connected = Some(i);
                ui.set("join_error", "");
                ui.set("joining", -1.0);
                ui.set("pass", "");
            }
            d.show(ui);
        }
    });
    let m = d.clone();
    ui.on("pick", move |ui| {
        let i = ui.event_value().map_or(-1.0, |v| v.num()) as i64;
        let mut d = m.borrow_mut();
        let Some(&(_, secured, _)) = usize::try_from(i).ok().and_then(|i| NETWORKS.get(i)) else { return };
        if d.connected == Some(i as usize) || d.join.is_some() {
            return;
        }
        if secured {
            ui.set("join_error", "");
            ui.set("joining", i as f64);
        } else {
            d.start(i as usize);
            d.show(ui);
        }
    });
    let m = d.clone();
    ui.on("connect", move |ui| {
        let i = ui.get("joining").map_or(-1.0, |v| v.num()) as i64;
        let mut d = m.borrow_mut();
        if let Ok(i) = usize::try_from(i)
            && i < NETWORKS.len()
            && d.join.is_none()
        {
            ui.set("join_error", "");
            d.start(i);
            d.show(ui);
        }
    });
    ui.on("power", move |ui| {
        let what = ui.event_value().map(|v| v.text()).unwrap_or_default();
        let text = if what == "off" { "Powering off… (simulated)" } else { "Restarting… (simulated)" };
        ui.set("power_state", text);
    });
    d
}
