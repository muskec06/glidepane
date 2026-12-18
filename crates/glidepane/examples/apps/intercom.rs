//! The in-flat intercom and home panel (phase-4/01o): a simulated door
//! station, door camera, lights and blinds behind
//! examples/apps/intercom/intercom.gp. The camera plays a recorded clip
//! (examples/apps/intercom/camera/NNN.jpg, 10 frames a second): the empty
//! entrance, then a courier who walks up and rings. Each new frame is
//! decoded and handed to the screen with `Ui::set_image("door", ..)`.

use glidepane::render::Pixmap;
use glidepane::ui::{Ui, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// A visitor rings this long after start, ms.
pub const RING_MS: f64 = 5000.0;
/// The clip frame where the visitor presses the bell.
pub const BELL_FRAME: usize = 38;
/// From this clip frame on the visitor stands and waits.
const WAIT_FROM: usize = 60;
/// A call nobody answers is missed after this long, ms.
pub const RING_FOR_MS: f64 = 30000.0;
/// The door stays unlocked this long, ms.
pub const OPEN_MS: f64 = 5000.0;

/// The clip's frames, found from this crate's folder upwards, else from the
/// working folder upwards (a tool outside this repository that includes this
/// module runs from a glidepane checkout).
fn load_camera() -> Vec<Vec<u8>> {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    let cwd = std::env::current_dir().unwrap_or_default();
    let found = [here, cwd]
        .iter()
        .flat_map(|p| p.ancestors().map(|a| a.join("examples/apps/intercom/camera")).collect::<Vec<_>>())
        .find(|d| d.is_dir());
    let Some(dir) = found else {
        return vec![];
    };
    (0..)
        .map(|i| std::fs::read(dir.join(format!("{i:03}.jpg"))))
        .take_while(Result::is_ok)
        .map(Result::unwrap)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Idle,
    Ringing,
    Talking,
}

/// The flat.
pub struct Intercom {
    pub call: Call,
    /// App time, ms.
    pub t: f64,
    /// When a visitor rings by itself (ms), if one will.
    pub ring_at: Option<f64>,
    pub visitor: bool,
    /// Per room: light on (0/1), brightness, blinds open.
    pub rooms: [[f64; 3]; 4],
    /// Newest first: time, event, detail.
    pub log: Vec<[String; 3]>,
    pub missed: i64,
    /// Camera frames handed to the screen.
    pub frames: u64,
    /// The clip: one JPEG per frame.
    pub camera: Vec<Vec<u8>>,
    /// When the visitor's clip started (app ms).
    pub clip: Option<f64>,
    shown: Option<usize>,
    since: f64,
    open_until: f64,
    leaves_at: Option<f64>,
}

impl Intercom {
    pub fn new() -> Self {
        Self {
            call: Call::Idle,
            t: 0.0,
            ring_at: Some(RING_MS),
            visitor: false,
            rooms: [[1.0, 0.7, 0.2], [1.0, 1.0, 0.0], [0.0, 0.4, 0.0], [0.0, 0.5, 1.0]],
            log: vec![
                ["17:05".into(), "Door opened".into(), "From this panel".into()],
                ["17:04".into(), "Answered".into(), "Call 0:21".into()],
                ["12:30".into(), "Missed call".into(), "Nobody answered".into()],
            ],
            missed: 0,
            frames: 0,
            camera: load_camera(),
            clip: None,
            shown: None,
            since: 0.0,
            open_until: 0.0,
            leaves_at: None,
        }
    }

    fn clock(&self) -> String {
        let m = 18 * 60 + 42 + (self.t / 60000.0) as i64;
        format!("{:02}:{:02}", m / 60 % 24, m % 60)
    }

    fn note(&mut self, what: &str, detail: String) {
        let at = self.clock();
        self.log.insert(0, [at, what.into(), detail]);
        self.log.truncate(50);
    }

    fn mmss(ms: f64) -> String {
        let s = (ms / 1000.0) as i64;
        format!("{}:{:02}", s / 60, s % 60)
    }

    pub fn door_open(&self) -> bool {
        self.t < self.open_until
    }

    /// The camera frame for now: the empty entrance, or the visitor's clip
    /// (the last four seconds play back and forth while they wait).
    pub fn camera_index(&self) -> usize {
        let n = self.camera.len();
        match self.clip {
            Some(start) if self.visitor && n > 0 => {
                let i = ((self.t - start).max(0.0) / 100.0) as usize;
                let tail = WAIT_FROM.min(n - 1);
                if i < n {
                    i
                } else {
                    let span = (n - 1 - tail).max(1);
                    let k = (i - n) % (2 * span);
                    if k < span { n - 1 - k } else { tail + (k - span) }
                }
            }
            _ => 0,
        }
    }

    /// Hands the camera frame to the screen when it changed.
    fn camera_out(&mut self, ui: &mut Ui) {
        let i = self.camera_index();
        if self.shown == Some(i) {
            return;
        }
        if let Some(pm) = self.camera.get(i).and_then(|b| Pixmap::decode_image(b, 16_000_000).ok()) {
            ui.set_image("door", pm);
            self.frames += 1;
            self.shown = Some(i);
        }
    }

    fn step(&mut self, ui: &mut Ui) {
        self.t += 100.0;
        if self.clip.is_none() && self.ring_at.is_some_and(|at| self.t >= at - BELL_FRAME as f64 * 100.0) {
            // the visitor walks up and rings when the clip reaches the bell
            self.clip = Some(self.t);
            self.visitor = true;
        }
        if self.ring_at.is_some_and(|at| self.t >= at) {
            self.ring_at = None;
            self.ring(ui);
        }
        if self.call == Call::Ringing && self.t - self.since >= RING_FOR_MS {
            self.call = Call::Idle;
            self.missed += 1;
            self.note("Missed call", "Nobody answered".into());
            self.leaves_at = Some(self.t + 5000.0);
        }
        if self.leaves_at.is_some_and(|at| self.t >= at) {
            self.leaves_at = None;
            self.visitor = false;
            self.clip = None;
        }
        self.camera_out(ui);
        self.show(ui);
    }

    /// A visitor rings: the panel shows the door.
    pub fn ring(&mut self, ui: &mut Ui) {
        if self.call == Call::Idle {
            self.call = Call::Ringing;
            if self.clip.is_none() || !self.visitor {
                self.clip = Some(self.t - BELL_FRAME as f64 * 100.0);
            }
            self.visitor = true;
            self.leaves_at = None;
            self.since = self.t;
            ui.set("page", 0i64);
            ui.set("muted", false);
            self.show(ui);
        }
    }

    fn show(&self, ui: &mut Ui) {
        ui.set("clock", self.clock());
        ui.set(
            "call",
            match self.call {
                Call::Idle => "idle",
                Call::Ringing => "ringing",
                Call::Talking => "talking",
            },
        );
        ui.set("call_time", Self::mmss(if self.call == Call::Talking { self.t - self.since } else { 0.0 }));
        ui.set("door_open", self.door_open());
        ui.set("visitor", self.visitor);
        let rooms: Vec<Value> = self.rooms.iter().map(|r| r.to_vec().into()).collect();
        ui.set("rooms", rooms);
        ui.set("lights_on", self.rooms.iter().filter(|r| r[0] > 0.5).count() as i64);
        let log: Vec<Value> =
            self.log.iter().map(|r| r.iter().map(|s| Value::from(s.as_str())).collect::<Vec<Value>>().into()).collect();
        ui.set("log", log);
        ui.set("missed", self.missed);
    }

    fn room(ui: &Ui) -> usize {
        (ui.get("room").map_or(0.0, |v| v.num()) as usize).min(3)
    }

    fn edit(ui: &Ui) -> f64 {
        ui.get("edit").map_or(0.0, |v| v.num()).clamp(0.0, 1.0)
    }
}

impl Default for Intercom {
    fn default() -> Self {
        Self::new()
    }
}

/// The app: the door station and the camera every 100 ms, and the screen's events.
pub fn setup(ui: &mut Ui) {
    setup_shared(ui);
}

/// As [`setup`], returning the flat for tests.
pub fn setup_shared(ui: &mut Ui) -> Rc<RefCell<Intercom>> {
    let f = Rc::new(RefCell::new(Intercom::new()));
    f.borrow_mut().camera_out(ui);
    f.borrow().show(ui);
    let m = f.clone();
    ui.every(100.0, move |ui, _| m.borrow_mut().step(ui));
    let on = |ui: &mut Ui, ev: &str, f: &Rc<RefCell<Intercom>>, act: fn(&mut Intercom, &mut Ui)| {
        let m = f.clone();
        ui.on(ev, move |ui| {
            let mut f = m.borrow_mut();
            act(&mut f, ui);
            f.show(ui);
        });
    };
    on(ui, "answer", &f, |f, ui| {
        if f.call == Call::Ringing {
            f.call = Call::Talking;
            f.since = f.t;
            ui.set("muted", false);
        }
    });
    on(ui, "decline", &f, |f, _| {
        if f.call == Call::Ringing {
            f.call = Call::Idle;
            f.note("Declined", "Call not taken".into());
            f.leaves_at = Some(f.t + 5000.0);
        }
    });
    on(ui, "hangup", &f, |f, _| {
        if f.call == Call::Talking {
            f.call = Call::Idle;
            let d = format!("Call {}", Intercom::mmss(f.t - f.since));
            f.note("Answered", d);
            f.leaves_at = Some(f.t + 5000.0);
        }
    });
    on(ui, "open_door", &f, |f, _| {
        if !f.door_open() {
            f.open_until = f.t + OPEN_MS;
            f.note("Door opened", "From this panel".into());
            if f.visitor {
                f.leaves_at = Some(f.t + 3000.0);
            }
        }
    });
    on(ui, "seen", &f, |f, ui| {
        if ui.get("page").map_or(0.0, |v| v.num()) == 2.0 {
            f.missed = 0;
        }
    });
    on(ui, "light", &f, |f, ui| {
        let r = Intercom::room(ui);
        f.rooms[r][0] = Intercom::edit(ui).round();
        ui.set("scene", -1i64);
    });
    on(ui, "dim", &f, |f, ui| {
        let r = Intercom::room(ui);
        f.rooms[r][1] = Intercom::edit(ui).max(0.05);
        ui.set("scene", -1i64);
    });
    on(ui, "blinds", &f, |f, ui| {
        let r = Intercom::room(ui);
        f.rooms[r][2] = Intercom::edit(ui);
        ui.set("scene", -1i64);
    });
    on(ui, "set_scene", &f, |f, ui| {
        // light on, brightness, blinds per room
        let s = ui.get("scene").map_or(0.0, |v| v.num()) as i64;
        f.rooms = match s {
            0 => [[1.0, 0.8, 1.0], [1.0, 1.0, 1.0], [0.0, 0.5, 1.0], [1.0, 0.6, 1.0]],
            1 => [[0.0, 0.7, 0.3], [0.0, 1.0, 0.3], [0.0, 0.4, 0.3], [0.0, 0.5, 0.3]],
            2 => [[1.0, 0.15, 0.0], [0.0, 1.0, 0.0], [0.0, 0.4, 0.0], [1.0, 0.1, 0.0]],
            _ => [[0.0, 0.7, 0.0], [0.0, 1.0, 0.0], [1.0, 0.1, 0.0], [0.0, 0.5, 0.0]],
        };
    });
    f
}
