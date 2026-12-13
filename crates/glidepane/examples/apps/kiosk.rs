//! The coffee kiosk (phase-4/01l): a simulated machine behind
//! examples/apps/kiosk/kiosk.gp. It owns the stock and the water tank, runs a
//! brew, returns to the menu 8 s after a drink is done and 30 s after the last
//! touch on a drink's page.

use glidepane::ui::{Ui, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// Name, image, price (EUR), in stock, description.
const DRINKS: [(&str, &str, f64, bool, &str); 6] = [
    ("Espresso", "images/espresso.jpg", 2.20, true, "Short and strong, a single shot."),
    ("Americano", "images/americano.jpg", 2.60, true, "Espresso with hot water."),
    ("Cappuccino", "images/cappuccino.jpg", 3.20, true, "Espresso, steamed milk, thick foam."),
    ("Latte", "images/latte.jpg", 3.40, true, "Espresso with plenty of milk."),
    ("Hot chocolate", "images/chocolate.jpg", 3.00, false, "Cocoa and milk, not too sweet."),
    ("Tea", "images/tea.jpg", 2.00, true, "Black tea, brewed for three minutes."),
];

/// Water per cup in litres, by size (small, medium, large).
pub const WATER: [f64; 3] = [0.25, 0.3, 0.4];
/// How long one cup takes, ms.
pub const BREW_MS: f64 = 6000.0;
/// Back to the menu this long after a drink is done, ms.
pub const DONE_MS: f64 = 8000.0;
/// Back to the menu this long after the last touch on a drink's page, ms.
pub const IDLE_MS: f64 = 30000.0;

/// The machine.
pub struct Kiosk {
    /// Litres left in the tank.
    pub water: f64,
    /// Which drinks can be made.
    pub stock: [bool; 6],
    /// App time, ms.
    pub t: f64,
    /// When the current brew started and how long it takes.
    pub brew: Option<(f64, f64)>,
    done_at: f64,
    last_touch: f64,
    seen: String,
}

impl Kiosk {
    pub fn new() -> Self {
        Self {
            water: 1.6,
            stock: DRINKS.map(|d| d.3),
            t: 0.0,
            brew: None,
            done_at: 0.0,
            last_touch: 0.0,
            seen: String::new(),
        }
    }

    fn clock(&self) -> String {
        let m = 8 * 60 + (self.t / 60000.0) as i64;
        format!("{:02}:{:02}", m / 60 % 24, m % 60)
    }

    fn show(&self, ui: &mut Ui) {
        let rows: Vec<Value> = DRINKS
            .iter()
            .zip(self.stock)
            .map(|(d, s)| {
                let r: Vec<Value> = vec![
                    d.0.into(),
                    d.1.into(),
                    format!("{:.2}", d.2).into(),
                    (if s { "1" } else { "0" }).into(),
                    d.4.into(),
                ];
                r.into()
            })
            .collect();
        ui.set("products", rows);
        ui.set("prices", DRINKS.map(|d| d.2).to_vec());
        ui.set("water", self.water);
        ui.set("clock", self.clock());
    }

    /// What the screen's choices look like now, to notice a touch.
    fn choices(ui: &Ui) -> String {
        ["page", "product", "size", "sugar", "cups"].map(|n| ui.get(n).map_or(String::new(), |v| v.text())).join("|")
    }

    fn step(&mut self, ui: &mut Ui) {
        self.t += 100.0;
        let page = ui.get("page").map_or(String::new(), |v| v.text());
        let seen = Self::choices(ui);
        if seen != self.seen {
            self.seen = seen;
            self.last_touch = self.t;
        }
        match page.as_str() {
            "brewing" => {
                if let Some((start, len)) = self.brew {
                    let f = ((self.t - start) / len).min(1.0);
                    ui.set("progress", f);
                    ui.set(
                        "step",
                        if f < 0.3 {
                            "Grinding the beans"
                        } else if f < 0.6 {
                            "Heating the water"
                        } else {
                            "Pouring"
                        },
                    );
                    if f >= 1.0 {
                        self.brew = None;
                        self.done_at = self.t;
                        ui.set("countdown", (DONE_MS / 1000.0) as i64);
                        ui.set("page", "done");
                    }
                }
            }
            "done" => {
                let left = DONE_MS - (self.t - self.done_at);
                ui.set("countdown", (left / 1000.0).ceil().max(0.0) as i64);
                if left <= 0.0 {
                    ui.set("page", "menu");
                }
            }
            "detail" if self.t - self.last_touch >= IDLE_MS => {
                ui.set("page", "menu");
            }
            _ => {}
        }
        self.show(ui);
    }

    fn start(&mut self, ui: &mut Ui) {
        let get = |n: &str| ui.get(n).map_or(0.0, |v| v.num());
        let (product, size, cups) = (get("product") as usize, (get("size") as usize).min(2), get("cups").max(1.0));
        if !self.stock.get(product).copied().unwrap_or(false) {
            ui.set("error_title", "Sold out");
            ui.set("error_text", "This drink is not available right now.");
            ui.set("page", "error");
            return;
        }
        let need = WATER[size] * cups;
        if self.water < need {
            ui.set("error_title", "Out of water");
            ui.set("error_text", "The machine needs a refill. Please ask the staff.");
            ui.set("page", "error");
            return;
        }
        self.water -= need;
        self.brew = Some((self.t, BREW_MS * cups));
        ui.set("progress", 0.0);
        ui.set("step", "Grinding the beans");
        ui.set("page", "brewing");
        self.show(ui);
    }
}

impl Default for Kiosk {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: the machine every 100 ms and the screen's events.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the machine for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Kiosk>> {
    let k = Rc::new(RefCell::new(Kiosk::new()));
    k.borrow().show(ui);
    let m = k.clone();
    ui.every(100.0, move |ui, _| m.borrow_mut().step(ui));
    let m = k.clone();
    ui.on("brew", move |ui| m.borrow_mut().start(ui));
    let m = k.clone();
    ui.on("cancel", move |ui| {
        m.borrow_mut().brew = None;
        ui.set("page", "menu");
    });
    k
}
