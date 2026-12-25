//! Touch and keys from Linux evdev, for `glidepane run` on
//! DRM/KMS where no compositor delivers input.
//!
//! `Decoder` turns the raw events of one device (type, code, value) into
//! `Action`s: the first finger of a touch screen is the pointer (multi-touch
//! protocol B or single touch), keys become the names `Ui::key` takes. After a
//! finger lifts, the pointer leaves the screen, so nothing stays hovered.
//! `Mapping` takes a touch position (0..1 on the panel) to screen pixels
//! through the panel's rotation, the display and the screen's placement.
//! Both are plain code, tested headlessly; reading devices is Linux only.

use crate::kms::Rotation;

// evdev constants (linux/input-event-codes.h)
pub const EV_SYN: u16 = 0x00;
pub const EV_KEY: u16 = 0x01;
pub const EV_ABS: u16 = 0x03;
pub const SYN_REPORT: u16 = 0;
/// The kernel's buffer overflowed: events up to the next report are lost.
pub const SYN_DROPPED: u16 = 3;
pub const ABS_X: u16 = 0x00;
pub const ABS_Y: u16 = 0x01;
pub const ABS_MT_SLOT: u16 = 0x2f;
pub const ABS_MT_POSITION_X: u16 = 0x35;
pub const ABS_MT_POSITION_Y: u16 = 0x36;
pub const ABS_MT_TRACKING_ID: u16 = 0x39;
pub const BTN_TOUCH: u16 = 0x14a;
const KEY_LEFTCTRL: u16 = 29;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_RIGHTSHIFT: u16 = 54;
const KEY_RIGHTCTRL: u16 = 97;
const KEY_CAPSLOCK: u16 = 58;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// The pointer at (x, y) on the panel, each 0..1; `down` while touching.
    Pointer { x: f64, y: f64, down: bool },
    /// The finger lifted: the pointer leaves the screen (no hover on touch).
    Leave,
    /// A key pressed: a key name for `Ui::key_down`.
    Key(String),
    /// The key held down repeats (`Ui::key_repeat`).
    KeyRepeat(String),
    /// The key let go (`Ui::key_up`).
    KeyUp(String),
}

/// Range of an absolute axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub min: i32,
    pub max: i32,
}

impl Axis {
    fn unit(self, v: i32) -> f64 {
        if self.max <= self.min {
            return 0.0;
        }
        // in f64: a device may report i32::MIN..i32::MAX (overflow in i32)
        ((v as f64 - self.min as f64) / (self.max as f64 - self.min as f64)).clamp(0.0, 1.0)
    }
}

/// State of one input device.
#[derive(Debug)]
pub struct Decoder {
    /// Multi-touch protocol B axes, or None for single touch (ABS_X/ABS_Y).
    mt: bool,
    ax: Axis,
    ay: Axis,
    slot: i32,
    /// The slot of the finger that is the pointer.
    primary: Option<i32>,
    /// The slot whose position the pointer reports (kept after a lift).
    shown: i32,
    /// Last position of each multi-touch slot (the kernel sends a value only
    /// when it changes), or the single-touch position in slot 0.
    slots: Vec<(i32, i32)>,
    /// Enter or Space held down: its code and name. Its release always comes
    /// out under that name, also when the device goes away.
    held: Option<(u16, String)>,
    /// After SYN_DROPPED: skip events up to the next SYN_REPORT.
    dropped: bool,
    touching: bool,
    was_touching: bool,
    moved: bool,
    shift: bool,
    ctrl: bool,
    caps: bool,
}

impl Decoder {
    pub fn new(mt: bool, ax: Axis, ay: Axis) -> Decoder {
        Decoder {
            mt,
            ax,
            ay,
            slot: 0,
            primary: None,
            shown: 0,
            slots: vec![(0, 0)],
            held: None,
            dropped: false,
            touching: false,
            was_touching: false,
            moved: false,
            shift: false,
            ctrl: false,
            caps: false,
        }
    }

    /// A keyboard (no touch axes).
    pub fn keys() -> Decoder {
        Decoder::new(false, Axis { min: 0, max: 0 }, Axis { min: 0, max: 0 })
    }

    /// The slot the device is on when opened (it keeps it across opens).
    pub fn with_slot(mut self, slot: i32) -> Decoder {
        self.slot = slot.clamp(0, MAX_SLOT);
        self
    }

    fn pos(&mut self) -> &mut (i32, i32) {
        let s = if self.mt { self.slot.clamp(0, MAX_SLOT) as usize } else { 0 };
        if self.slots.len() <= s {
            self.slots.resize(s + 1, (0, 0));
        }
        &mut self.slots[s]
    }

    /// Where the pointer is: the primary finger's slot (single touch: slot 0).
    fn pointer(&self) -> (i32, i32) {
        let s = if self.mt { self.shown.clamp(0, MAX_SLOT) as usize } else { 0 };
        self.slots.get(s).copied().unwrap_or_default()
    }

    /// One raw event; actions come on a key press or at the end of a report.
    pub fn feed(&mut self, ty: u16, code: u16, value: i32) -> Vec<Action> {
        if self.dropped {
            if (ty, code) == (EV_SYN, SYN_REPORT) {
                return self.resync();
            }
            return vec![];
        }
        match (ty, code) {
            (EV_SYN, SYN_DROPPED) => self.dropped = true,
            (EV_ABS, ABS_MT_SLOT) if self.mt => self.slot = value.clamp(0, MAX_SLOT),
            (EV_ABS, ABS_MT_TRACKING_ID) if self.mt => {
                if value >= 0 && self.primary.is_none() {
                    self.primary = Some(self.slot);
                    self.shown = self.slot;
                    self.touching = true;
                } else if value < 0 && self.primary == Some(self.slot) {
                    self.primary = None;
                    self.touching = false;
                }
            }
            (EV_ABS, ABS_MT_POSITION_X) if self.mt => {
                self.pos().0 = value;
                self.moved |= self.primary == Some(self.slot);
            }
            (EV_ABS, ABS_MT_POSITION_Y) if self.mt => {
                self.pos().1 = value;
                self.moved |= self.primary == Some(self.slot);
            }
            (EV_ABS, ABS_X) if !self.mt => {
                self.pos().0 = value;
                self.moved = true;
            }
            (EV_ABS, ABS_Y) if !self.mt => {
                self.pos().1 = value;
                self.moved = true;
            }
            (EV_KEY, BTN_TOUCH) if !self.mt => self.touching = value != 0,
            (EV_KEY, KEY_LEFTSHIFT | KEY_RIGHTSHIFT) => self.shift = value != 0,
            (EV_KEY, KEY_LEFTCTRL | KEY_RIGHTCTRL) => self.ctrl = value != 0,
            (EV_KEY, KEY_CAPSLOCK) if value == 1 => self.caps = !self.caps,
            // 1: press, 2: auto-repeat, 0: let go
            (EV_KEY, c) if value == 0 && self.held.as_ref().is_some_and(|h| h.0 == c) => {
                return self.held.take().map(|h| Action::KeyUp(h.1)).into_iter().collect();
            }
            (EV_KEY, c) => {
                if let Some(k) = key_name(c, self.shift, self.ctrl, self.caps) {
                    if value == 1 && matches!(k.as_str(), "Enter" | "Space") {
                        self.held = Some((c, k.clone()));
                    }
                    return vec![match value {
                        1 => Action::Key(k),
                        0 => Action::KeyUp(k),
                        _ => Action::KeyRepeat(k),
                    }];
                }
            }
            (EV_SYN, SYN_REPORT) => return self.report(),
            _ => {}
        }
        vec![]
    }

    fn report(&mut self) -> Vec<Action> {
        let mut out = vec![];
        if self.touching || self.was_touching {
            if self.touching != self.was_touching || self.moved {
                let (px, py) = self.pointer();
                let (x, y) = (self.ax.unit(px), self.ay.unit(py));
                out.push(Action::Pointer { x, y, down: self.touching });
            }
            if !self.touching {
                out.push(Action::Leave);
            }
        }
        self.was_touching = self.touching;
        self.moved = false;
        out
    }

    /// The report after SYN_DROPPED: what happened in between is unknown, so
    /// the touch ends without a click (Leave), a held Enter or Space is let
    /// go and modifiers are released.
    /// A finger still down is ignored until it lifts.
    fn resync(&mut self) -> Vec<Action> {
        self.dropped = false;
        let mut out = if self.touching || self.was_touching { vec![Action::Leave] } else { vec![] };
        out.extend(self.held.take().map(|h| Action::KeyUp(h.1)));
        self.touching = false;
        self.was_touching = false;
        self.primary = None;
        self.moved = false;
        self.shift = false;
        self.ctrl = false;
        out
    }

    /// The device is gone: end a touch in progress.
    pub fn gone(&mut self) -> Vec<Action> {
        self.resync()
    }
}

/// Highest multi-touch slot kept (panels report up to 10 or so).
const MAX_SLOT: i32 = 63;

/// The name `Ui::key` takes for a Linux key code (US layout), or None.
pub fn key_name(code: u16, shift: bool, ctrl: bool, caps: bool) -> Option<String> {
    const ROW1: &str = "1234567890-=";
    const ROW1_SHIFT: &str = "!@#$%^&*()_+";
    let named = match code {
        1 => "Escape",
        14 => "Backspace",
        15 => "Tab",
        28 | 96 => "Enter",
        57 => "Space",
        102 => "Home",
        103 => "ArrowUp",
        104 => "PageUp",
        105 => "ArrowLeft",
        106 => "ArrowRight",
        107 => "End",
        108 => "ArrowDown",
        109 => "PageDown",
        111 => "Delete",
        _ => "",
    };
    let ctrl_p = if ctrl { "Ctrl+" } else { "" };
    if !named.is_empty() {
        return Some(format!("{ctrl_p}{}{named}", if shift { "Shift+" } else { "" }));
    }
    let ch = match code {
        2..=13 => {
            let i = (code - 2) as usize;
            (if shift { ROW1_SHIFT } else { ROW1 }).chars().nth(i)
        }
        16..=25 => "qwertyuiop".chars().nth((code - 16) as usize),
        30..=38 => "asdfghjkl".chars().nth((code - 30) as usize),
        44..=50 => "zxcvbnm".chars().nth((code - 44) as usize),
        26 => Some(if shift { '{' } else { '[' }),
        27 => Some(if shift { '}' } else { ']' }),
        39 => Some(if shift { ':' } else { ';' }),
        40 => Some(if shift { '"' } else { '\'' }),
        41 => Some(if shift { '~' } else { '`' }),
        43 => Some(if shift { '|' } else { '\\' }),
        51 => Some(if shift { '<' } else { ',' }),
        52 => Some(if shift { '>' } else { '.' }),
        53 => Some(if shift { '?' } else { '/' }),
        _ => None,
    }?;
    if ctrl {
        return Some(format!("Ctrl+{}", ch.to_ascii_lowercase()));
    }
    let upper = ch.is_ascii_alphabetic() && (shift != caps);
    Some(if upper { ch.to_ascii_uppercase() } else { ch }.to_string())
}

/// From a touch position on the panel (0..1) to screen pixels.
#[derive(Clone, Copy, Debug)]
pub struct Mapping {
    /// How the panel is turned against the display, clockwise.
    pub panel: Rotation,
    /// Display size in pixels.
    pub display: (u32, u32),
    /// Where the turned screen sits on the display (kms::place).
    pub at: (u32, u32),
    /// The screen's rotation on the display and its own size.
    pub rotation: Rotation,
    pub screen: (u32, u32),
}

impl Mapping {
    pub fn to_screen(&self, x: f64, y: f64) -> (f64, f64) {
        // turn the panel coordinates onto the display (unit square)
        let (ux, uy) = match self.panel {
            Rotation::R0 => (x, y),
            Rotation::R90 => (1.0 - y, x),
            Rotation::R180 => (1.0 - x, 1.0 - y),
            Rotation::R270 => (y, 1.0 - x),
        };
        let tx = ux * self.display.0 as f64 - self.at.0 as f64;
        let ty = uy * self.display.1 as f64 - self.at.1 as f64;
        // undo the screen's rotation (kms::Rotation::map, continuous)
        let (w, h) = (self.screen.0 as f64, self.screen.1 as f64);
        match self.rotation {
            Rotation::R0 => (tx, ty),
            Rotation::R90 => (ty, h - tx),
            Rotation::R180 => (w - tx, h - ty),
            Rotation::R270 => (w - ty, tx),
        }
    }
}

#[cfg(target_os = "linux")]
pub use device::Devices;

#[cfg(target_os = "linux")]
mod device {
    use super::*;
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};

    const fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
        (dir << 30) | (size << 16) | ((b'E' as u64) << 8) | nr
    }
    const READ: u64 = 2;
    const WRITE: u64 = 1;

    fn bits(fd: i32, ev: u16, len: usize) -> Vec<u8> {
        let mut b = vec![0u8; len];
        let req = ioc(READ, 0x20 + ev as u64, len as u64);
        let r = unsafe { libc::ioctl(fd, req as _, b.as_mut_ptr()) };
        if r < 0 {
            b.fill(0);
        }
        b
    }

    fn has(b: &[u8], bit: u16) -> bool {
        b.get(bit as usize / 8).is_some_and(|x| x & (1 << (bit % 8)) != 0)
    }

    /// EVIOCGABS: value, minimum, maximum, fuzz, flat, resolution.
    fn absinfo(fd: i32, code: u16) -> [i32; 6] {
        let mut info = [0i32; 6];
        let req = ioc(READ, 0x40 + code as u64, 24);
        let r = unsafe { libc::ioctl(fd, req as _, info.as_mut_ptr()) };
        if r < 0 { [0; 6] } else { info }
    }

    fn axis(fd: i32, code: u16) -> Axis {
        let info = absinfo(fd, code);
        Axis { min: info[1], max: info[2] }
    }

    /// EVIOCGPROP: INPUT_PROP_DIRECT marks a touch screen (a touchpad or a
    /// pen tablet has touch axes too, but is not on the display).
    fn direct(fd: i32) -> bool {
        let mut props = [0u8; 4];
        let r = unsafe { libc::ioctl(fd, ioc(READ, 0x09, 4) as _, props.as_mut_ptr()) };
        r >= 0 && props[0] & (1 << INPUT_PROP_DIRECT) != 0
    }
    const INPUT_PROP_DIRECT: u8 = 0x01;

    struct Dev {
        path: PathBuf,
        file: std::fs::File,
        dec: Decoder,
        touch: bool,
    }

    /// The touch screens and keyboards that `glidepane run` reads.
    pub struct Devices {
        devs: Vec<Dev>,
    }

    impl Devices {
        /// `paths`, or when empty every /dev/input/eventN that is a touch
        /// screen or a keyboard. Each is grabbed: its events go to Glidepane
        /// only (not to the console under the display).
        pub fn open(paths: &[PathBuf]) -> Devices {
            let list: Vec<PathBuf> = if paths.is_empty() {
                let mut v: Vec<PathBuf> = std::fs::read_dir("/dev/input")
                    .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
                    .unwrap_or_default();
                v.retain(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("event")));
                v.sort();
                v
            } else {
                paths.to_vec()
            };
            let mut denied = 0;
            let devs: Vec<Dev> = list.iter().filter_map(|p| Self::one(p, !paths.is_empty(), &mut denied)).collect();
            if denied > 0 {
                eprintln!(
                    "glidepane run: {denied} input device(s) not readable: run as root or add the user to the `input` group"
                );
            }
            if devs.is_empty() {
                eprintln!("glidepane run: no touch screen or keyboard found (--input /dev/input/eventN names one)");
            }
            Devices { devs }
        }

        fn one(path: &Path, named: bool, denied: &mut usize) -> Option<Dev> {
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(path)
                .map_err(|e| {
                    if named {
                        eprintln!("glidepane run: {}: {e}", path.display())
                    } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                        *denied += 1;
                    }
                })
                .ok()?;
            let fd = file.as_raw_fd();
            let abs = bits(fd, EV_ABS, 8);
            let keys = bits(fd, EV_KEY, 96);
            let mt = has(&abs, ABS_MT_POSITION_X) && has(&abs, ABS_MT_TRACKING_ID);
            let st = has(&abs, ABS_X) && has(&keys, BTN_TOUCH);
            let keyboard = has(&keys, 30) && has(&keys, 28); // KEY_A, KEY_ENTER
            // found by scanning: only screens (a named device is taken as is)
            let (mt, st) = if named || direct(fd) { (mt, st) } else { (false, false) };
            let dec = if mt {
                let slot = absinfo(fd, ABS_MT_SLOT)[0];
                Decoder::new(true, axis(fd, ABS_MT_POSITION_X), axis(fd, ABS_MT_POSITION_Y)).with_slot(slot)
            } else if st {
                Decoder::new(false, axis(fd, ABS_X), axis(fd, ABS_Y))
            } else if keyboard {
                Decoder::keys()
            } else {
                if named {
                    eprintln!("glidepane run: {}: neither a touch screen nor a keyboard, not used", path.display());
                }
                return None; // a mouse, a touchpad, a power button, ...
            };
            let one: libc::c_int = 1;
            if unsafe { libc::ioctl(fd, ioc(WRITE, 0x90, 4) as _, &one) } < 0 {
                // EVIOCGRAB: another program has it; its events still arrive
                eprintln!(
                    "glidepane run: {}: not grabbed ({}), the console may see its keys too",
                    path.display(),
                    std::io::Error::last_os_error()
                );
            }
            Some(Dev { path: path.to_path_buf(), file, dec, touch: mt || st })
        }

        /// No devices.
        pub fn none() -> Devices {
            Devices { devs: vec![] }
        }

        /// What was found, for the log: (path, "touch" | "keys").
        pub fn list(&self) -> Vec<(String, &'static str)> {
            self.devs.iter().map(|d| (d.path.display().to_string(), if d.touch { "touch" } else { "keys" })).collect()
        }

        /// Raw file descriptors, for poll(2).
        pub fn fds(&self) -> Vec<i32> {
            self.devs.iter().map(|d| d.file.as_raw_fd()).collect()
        }

        /// Reads what is waiting on every device (never blocks). A device
        /// that went away (unplugged) is dropped; a touch on it ends.
        pub fn poll(&mut self) -> Vec<Action> {
            let size = std::mem::size_of::<libc::input_event>();
            let mut out = vec![];
            let mut buf = vec![0u8; size * 64];
            let mut gone = vec![];
            for (i, d) in self.devs.iter_mut().enumerate() {
                loop {
                    let n = match d.file.read(&mut buf) {
                        Ok(n) if n >= size => n,
                        Ok(_) => break,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(e) => {
                            eprintln!("glidepane run: input {}: {e}, no longer read", d.path.display());
                            out.extend(d.dec.gone());
                            gone.push(i);
                            break;
                        }
                    };
                    for c in buf[..n - n % size].chunks_exact(size) {
                        let e: libc::input_event = unsafe { std::ptr::read_unaligned(c.as_ptr().cast()) };
                        out.extend(d.dec.feed(e.type_, e.code, e.value));
                    }
                }
            }
            for i in gone.into_iter().rev() {
                self.devs.remove(i);
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Decoder, events: &[(u16, u16, i32)]) -> Vec<Action> {
        events.iter().flat_map(|&(t, c, v)| d.feed(t, c, v)).collect()
    }

    const R: (u16, u16, i32) = (EV_SYN, SYN_REPORT, 0);
    const AX: Axis = Axis { min: 0, max: 1000 };

    #[test]
    fn extreme_axis_ranges_do_not_overflow() {
        let a = Axis { min: i32::MIN, max: i32::MAX };
        assert_eq!(a.unit(i32::MIN), 0.0);
        assert_eq!(a.unit(i32::MAX), 1.0);
        assert!((a.unit(0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn multi_touch_tap_and_drag_follow_the_first_finger() {
        let mut d = Decoder::new(true, AX, AX);
        let a = run(
            &mut d,
            &[
                (EV_ABS, ABS_MT_SLOT, 0),
                (EV_ABS, ABS_MT_TRACKING_ID, 7),
                (EV_ABS, ABS_MT_POSITION_X, 250),
                (EV_ABS, ABS_MT_POSITION_Y, 500),
                (EV_KEY, BTN_TOUCH, 1),
                R,
                (EV_ABS, ABS_MT_POSITION_X, 300),
                R,
                // a second finger is ignored
                (EV_ABS, ABS_MT_SLOT, 1),
                (EV_ABS, ABS_MT_TRACKING_ID, 8),
                (EV_ABS, ABS_MT_POSITION_X, 900),
                R,
                (EV_ABS, ABS_MT_SLOT, 0),
                (EV_ABS, ABS_MT_TRACKING_ID, -1),
                R,
            ],
        );
        assert_eq!(
            a,
            vec![
                Action::Pointer { x: 0.25, y: 0.5, down: true },
                Action::Pointer { x: 0.3, y: 0.5, down: true },
                Action::Pointer { x: 0.3, y: 0.5, down: false },
                Action::Leave,
            ]
        );
        // the second finger does not become the pointer while it stays
        assert!(run(&mut d, &[(EV_ABS, ABS_MT_SLOT, 1), (EV_ABS, ABS_MT_POSITION_X, 950), R]).is_empty());
    }

    #[test]
    fn single_touch_uses_btn_touch() {
        let mut d = Decoder::new(false, Axis { min: 100, max: 300 }, AX);
        let a = run(
            &mut d,
            &[(EV_ABS, ABS_X, 200), (EV_ABS, ABS_Y, 0), (EV_KEY, BTN_TOUCH, 1), R, (EV_KEY, BTN_TOUCH, 0), R],
        );
        assert_eq!(
            a,
            vec![
                Action::Pointer { x: 0.5, y: 0.0, down: true },
                Action::Pointer { x: 0.5, y: 0.0, down: false },
                Action::Leave
            ]
        );
        // moving without touching says nothing (a hovering pen)
        assert!(run(&mut d, &[(EV_ABS, ABS_X, 250), R]).is_empty());
    }

    #[test]
    fn keys_have_the_names_ui_key_takes() {
        let mut d = Decoder::keys();
        let a = run(
            &mut d,
            &[
                (EV_KEY, 15, 1), // Tab
                (EV_KEY, 15, 0),
                (EV_KEY, 42, 1), // Shift down
                (EV_KEY, 15, 1), // Shift+Tab
                (EV_KEY, 30, 1), // A
                (EV_KEY, 2, 1),  // !
                (EV_KEY, 42, 0),
                (EV_KEY, 30, 2), // a (repeat)
                (EV_KEY, 29, 1), // Ctrl
                (EV_KEY, 47, 1), // Ctrl+v
                (EV_KEY, 29, 0),
                (EV_KEY, 105, 1), // ArrowLeft
                (EV_KEY, 57, 1),  // Space
                (EV_KEY, 999, 1), // unknown
            ],
        );
        let names: Vec<String> = a
            .into_iter()
            .map(|x| match x {
                Action::Key(k) => k,
                Action::KeyRepeat(k) => format!("{k} (repeat)"),
                Action::KeyUp(k) => format!("{k} (up)"),
                o => panic!("{o:?}"),
            })
            .collect();
        assert_eq!(names, ["Tab", "Tab (up)", "Shift+Tab", "A", "!", "a (repeat)", "Ctrl+v", "ArrowLeft", "Space"]);
    }

    #[test]
    fn mapping_undoes_placement_and_rotations() {
        let m = Mapping {
            panel: Rotation::R0,
            display: (1000, 800),
            at: (100, 200),
            rotation: Rotation::R0,
            screen: (800, 400),
        };
        assert_eq!(m.to_screen(0.5, 0.5), (400.0, 200.0));
        // a screen turned 90 degrees: its (x, y) shows at (h - y, x) of the turned box
        let m = Mapping { rotation: Rotation::R90, screen: (400, 800), at: (100, 0), ..m };
        let (x, y) = (30.0, 50.0);
        let (tx, ty) = (800.0 - y + 100.0, x);
        let p = m.to_screen(tx / 1000.0, ty / 800.0);
        assert!((p.0 - x).abs() < 1e-9 && (p.1 - y).abs() < 1e-9, "{p:?}");
        // a panel mounted upside down
        let m = Mapping { panel: Rotation::R180, rotation: Rotation::R0, screen: (1000, 800), at: (0, 0), ..m };
        assert_eq!(m.to_screen(0.25, 0.25), (750.0, 600.0));
    }

    #[test]
    fn dropped_events_end_the_touch_without_a_click() {
        let mut d = Decoder::new(true, AX, AX);
        let a = run(&mut d, &[(EV_ABS, ABS_MT_TRACKING_ID, 1), (EV_ABS, ABS_MT_POSITION_X, 500), R]);
        assert_eq!(a, vec![Action::Pointer { x: 0.5, y: 0.0, down: true }]);
        // the lift is lost in the overflow; the shift press too
        let a = run(&mut d, &[(EV_SYN, SYN_DROPPED, 0), (EV_ABS, ABS_MT_TRACKING_ID, -1), (EV_KEY, 42, 1), R]);
        assert_eq!(a, vec![Action::Leave]);
        // the next touch is a fresh press, keys are not shifted
        let a = run(&mut d, &[(EV_ABS, ABS_MT_TRACKING_ID, 2), (EV_ABS, ABS_MT_POSITION_X, 100), R]);
        assert_eq!(a, vec![Action::Pointer { x: 0.1, y: 0.0, down: true }]);
        assert_eq!(run(&mut d, &[(EV_KEY, 30, 1)]), vec![Action::Key("a".into())]);
    }

    #[test]
    fn a_held_enter_is_always_let_go() {
        // Shift comes down while Enter is held: the release keeps its name
        let mut d = Decoder::new(true, AX, AX);
        let a = run(&mut d, &[(EV_KEY, 28, 1), (EV_KEY, 42, 1), (EV_KEY, 28, 0)]);
        assert_eq!(a, vec![Action::Key("Enter".into()), Action::KeyUp("Enter".into())]);
        // unplugged, or the release lost in an overflow
        let mut d = Decoder::new(true, AX, AX);
        run(&mut d, &[(EV_KEY, 57, 1)]);
        assert_eq!(d.gone(), vec![Action::KeyUp("Space".into())]);
        assert_eq!(d.gone(), vec![]);
        run(&mut d, &[(EV_KEY, 28, 1)]);
        assert_eq!(run(&mut d, &[(EV_SYN, SYN_DROPPED, 0), R]), vec![Action::KeyUp("Enter".into())]);
    }

    #[test]
    fn each_finger_keeps_its_own_position() {
        let mut d = Decoder::new(true, AX, AX).with_slot(3);
        // two fingers: slot 3 (current at open, no SLOT event) and slot 4
        run(
            &mut d,
            &[
                (EV_ABS, ABS_MT_TRACKING_ID, 1),
                (EV_ABS, ABS_MT_POSITION_X, 100),
                (EV_ABS, ABS_MT_POSITION_Y, 100),
                (EV_ABS, ABS_MT_SLOT, 4),
                (EV_ABS, ABS_MT_TRACKING_ID, 2),
                (EV_ABS, ABS_MT_POSITION_X, 900),
                (EV_ABS, ABS_MT_POSITION_Y, 900),
                R,
            ],
        );
        // the first finger lifts under its real slot: the pointer is up
        let a = run(&mut d, &[(EV_ABS, ABS_MT_SLOT, 3), (EV_ABS, ABS_MT_TRACKING_ID, -1), R]);
        assert_eq!(a, vec![Action::Pointer { x: 0.1, y: 0.1, down: false }, Action::Leave]);
        // the second lifts; a new finger in slot 4 changes only x: its y is
        // slot 4's last y (900), not the first finger's
        run(&mut d, &[(EV_ABS, ABS_MT_SLOT, 4), (EV_ABS, ABS_MT_TRACKING_ID, -1), R]);
        let a = run(&mut d, &[(EV_ABS, ABS_MT_TRACKING_ID, 3), (EV_ABS, ABS_MT_POSITION_X, 500), R]);
        assert_eq!(a, vec![Action::Pointer { x: 0.5, y: 0.9, down: true }]);
    }
}
