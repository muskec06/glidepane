//! Direct DRM/KMS output: a `.gp` screen on a display without a
//! compositor. Two dumb buffers (XRGB8888, else XBGR8888 or RGB565, whichever
//! the display offers) are flipped on vblank; the CPU
//! renderer keeps a full pixmap and only the damaged regions are drawn and
//! copied. The screen keeps its size from the `.gp` file and is centred in
//! the display mode, turned by 0, 90, 180 or 270 degrees.
//!
//! The copy (`blit`) and placement (`place`) are plain functions tested
//! headlessly; the device loop is Linux only and runs in CI on `vkms`.

use glidepane_core::scene::IRect;
use glidepane_render::Pixmap;

/// Rotation of the screen on the display, clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    R0,
    R90,
    R180,
    R270,
}

impl Rotation {
    pub fn from_degrees(d: u32) -> Option<Rotation> {
        Some(match d {
            0 => Rotation::R0,
            90 => Rotation::R90,
            180 => Rotation::R180,
            270 => Rotation::R270,
            _ => return None,
        })
    }

    /// Size of a `w` x `h` screen once turned.
    pub fn turned(self, w: u32, h: u32) -> (u32, u32) {
        match self {
            Rotation::R0 | Rotation::R180 => (w, h),
            Rotation::R90 | Rotation::R270 => (h, w),
        }
    }

    /// Where pixel (x, y) of a `w` x `h` screen lands in the turned screen.
    #[inline]
    pub fn map(self, x: u32, y: u32, w: u32, h: u32) -> (u32, u32) {
        match self {
            Rotation::R0 => (x, y),
            Rotation::R90 => (h - 1 - y, x),
            Rotation::R180 => (w - 1 - x, h - 1 - y),
            Rotation::R270 => (y, w - 1 - x),
        }
    }
}

/// The top-left corner of the turned screen centred in a `dw` x `dh` display;
/// None when it does not fit.
pub fn place(w: u32, h: u32, rot: Rotation, dw: u32, dh: u32) -> Option<(u32, u32)> {
    let (tw, th) = rot.turned(w, h);
    (tw <= dw && th <= dh).then(|| ((dw - tw) / 2, (dh - th) / 2))
}

/// Pixel format of the display buffers: what the display's planes offer,
/// in this order of preference (BeagleBone-class LCD controllers may lack
/// XRGB8888).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Little endian B, G, R, X.
    Xrgb8888,
    /// Little endian R, G, B, X.
    Xbgr8888,
    /// 16 bits: 5 red, 6 green, 5 blue, little endian.
    Rgb565,
}

impl Format {
    pub fn bytes(self) -> usize {
        if self == Format::Rgb565 { 2 } else { 4 }
    }

    #[inline]
    fn put(self, p: &[u8], d: &mut [u8]) {
        match self {
            Format::Xrgb8888 => d.copy_from_slice(&[p[2], p[1], p[0], 0xff]),
            Format::Xbgr8888 => d.copy_from_slice(&[p[0], p[1], p[2], 0xff]),
            Format::Rgb565 => {
                let v = ((p[0] as u16 >> 3) << 11) | ((p[1] as u16 >> 2) << 5) | (p[2] as u16 >> 3);
                d.copy_from_slice(&v.to_le_bytes());
            }
        }
    }

    /// RGBA of a buffer pixel (565 widened by repeating the high bits).
    fn get(self, d: &[u8]) -> [u8; 4] {
        match self {
            Format::Xrgb8888 => [d[2], d[1], d[0], 0xff],
            Format::Xbgr8888 => [d[0], d[1], d[2], 0xff],
            Format::Rgb565 => {
                let v = u16::from_le_bytes([d[0], d[1]]);
                let (r, g, b) = ((v >> 11) as u8, ((v >> 5) & 0x3f) as u8, (v & 0x1f) as u8);
                [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2), 0xff]
            }
        }
    }
}

/// Copies `rect` of `src` (RGBA) into a display buffer of format `fmt` with
/// `pitch` bytes per row, turned by `rot` and placed at `at`.
pub fn blit(src: &Pixmap, rect: IRect, dst: &mut [u8], pitch: usize, rot: Rotation, at: (u32, u32), fmt: Format) {
    let (w, h) = (src.width, src.height);
    let bp = fmt.bytes();
    let x1 = (rect.x + rect.w).min(w);
    let y1 = (rect.y + rect.h).min(h);
    for y in rect.y.min(h)..y1 {
        let row = (y * w) as usize * 4;
        if rot == Rotation::R0 {
            // the common case: one run per row
            let o = (at.1 + y) as usize * pitch + (at.0 + rect.x) as usize * bp;
            let s = &src.data[row + rect.x as usize * 4..row + x1 as usize * 4];
            for (d, p) in dst[o..o + s.len() / 4 * bp].chunks_exact_mut(bp).zip(s.as_chunks::<4>().0) {
                fmt.put(p, d);
            }
            continue;
        }
        for x in rect.x.min(w)..x1 {
            let p = &src.data[row + x as usize * 4..row + x as usize * 4 + 4];
            let (tx, ty) = rot.map(x, y, w, h);
            let o = (at.1 + ty) as usize * pitch + (at.0 + tx) as usize * bp;
            fmt.put(p, &mut dst[o..o + bp]);
        }
    }
}

/// Reads the screen back out of a display buffer (the inverse of [`blit`]),
/// for tests and `--grab`.
pub fn grab(dst: &[u8], pitch: usize, w: u32, h: u32, rot: Rotation, at: (u32, u32), fmt: Format) -> Pixmap {
    let bp = fmt.bytes();
    let mut pm = Pixmap::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (tx, ty) = rot.map(x, y, w, h);
            let o = (at.1 + ty) as usize * pitch + (at.0 + tx) as usize * bp;
            let i = (y * w + x) as usize * 4;
            pm.data[i..i + 4].copy_from_slice(&fmt.get(&dst[o..o + bp]));
        }
    }
    pm
}

/// Options of `glidepane run`.
/// How `run` sizes the screen to the display.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// 1 when the screen fits, else shrunk to fit.
    Auto,
    /// As large as fits (grows or shrinks).
    Fit,
    /// This factor.
    Fixed(f64),
}

/// The scale factor for a screen of `lw` x `lh` (screen units) on a
/// `dw` x `dh` display turned by `rot`.
pub fn choose_scale(scale: Scale, lw: f64, lh: f64, rot: Rotation, dw: u32, dh: u32) -> f64 {
    let (dw, dh) = turned(rot, dw, dh);
    let fit = (dw as f64 / lw).min(dh as f64 / lh);
    match scale {
        Scale::Auto => {
            if fit >= 1.0 {
                1.0
            } else {
                fit
            }
        }
        Scale::Fit => fit,
        Scale::Fixed(k) => k,
    }
}

/// The display as the screen sees it: sides swapped for 90 and 270.
pub fn turned(rot: Rotation, dw: u32, dh: u32) -> (u32, u32) {
    match rot {
        Rotation::R90 | Rotation::R270 => (dh, dw),
        _ => (dw, dh),
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    /// DRM device; None: the first /dev/dri/cardN with a connected display.
    pub device: Option<std::path::PathBuf>,
    /// Display mode `(w, h)`; None: the connector's preferred mode.
    pub mode: Option<(u32, u32)>,
    pub rotation: Rotation,
    pub scale: Scale,
    /// Stop after this many presented frames (tests, benches); None: until
    /// SIGINT or SIGTERM.
    pub frames: Option<u64>,
    /// Stop after this many seconds; None: no limit.
    pub seconds: Option<f64>,
    /// Write what the display shows at the end (the screen area) as PNG.
    pub grab: Option<std::path::PathBuf>,
    /// Input devices; empty: every touch screen and keyboard found.
    pub input: Vec<std::path::PathBuf>,
    /// Read no input devices.
    pub no_input: bool,
    /// How the touch panel is turned against the display, clockwise.
    pub touch_rotation: Rotation,
    /// Read control lines from stdin ([`crate::control`]); the folders an
    /// `image` line may read. None: stdin is not read.
    pub control: Option<Vec<std::path::PathBuf>>,
}

#[cfg(target_os = "linux")]
pub use device::run;

#[cfg(target_os = "linux")]
mod device {
    use super::*;
    use crate::ui::Ui;
    use drm::ClientCapability;
    use drm::Device as _;
    use drm::buffer::{Buffer, DrmFourcc, DrmModifier, PlanarBuffer};
    use drm::control::{
        Device as ControlDevice, Event, FbCmd2Flags, Mode, ModeTypeFlags, PageFlipFlags, connector, crtc,
        dumbbuffer::DumbBuffer, framebuffer,
    };
    use glidepane_render::{CpuRenderer, Fonts, Renderer};
    use std::os::fd::{AsFd, BorrowedFd};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    struct Card(std::fs::File);
    impl AsFd for Card {
        fn as_fd(&self) -> BorrowedFd<'_> {
            self.0.as_fd()
        }
    }
    impl drm::Device for Card {}
    impl ControlDevice for Card {}

    static STOP: AtomicBool = AtomicBool::new(false);
    extern "C" fn on_signal(_: libc::c_int) {
        STOP.store(true, Ordering::SeqCst);
    }

    /// SIGINT, SIGTERM, SIGHUP and SIGQUIT stop the loop (which then gives the
    /// display back). No SA_RESTART: a blocking call returns EINTR.
    fn catch_signals() {
        unsafe {
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = on_signal as *const () as libc::sighandler_t;
            libc::sigemptyset(&mut sa.sa_mask);
            for s in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT] {
                libc::sigaction(s, &sa, std::ptr::null_mut());
            }
        }
    }

    /// A line on stdout for whoever started us; a closed pipe is not an error
    /// (`println!` would panic and skip giving the display back).
    fn say(line: &str) {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}").and_then(|_| out.flush());
    }

    /// A dumb buffer as a framebuffer source with an explicit format.
    struct Planar<'a>(&'a DumbBuffer);
    impl PlanarBuffer for Planar<'_> {
        fn size(&self) -> (u32, u32) {
            self.0.size()
        }
        fn format(&self) -> DrmFourcc {
            self.0.format()
        }
        fn modifier(&self) -> Option<DrmModifier> {
            None
        }
        fn pitches(&self) -> [u32; 4] {
            [self.0.pitch(), 0, 0, 0]
        }
        fn handles(&self) -> [Option<drm::buffer::Handle>; 4] {
            [Some(self.0.handle()), None, None, None]
        }
        fn offsets(&self) -> [u32; 4] {
            [0; 4]
        }
    }

    /// The format to draw in: the first of XRGB8888, XBGR8888, RGB565 that a
    /// plane of `crtc` offers (XRGB8888 when the driver does not tell).
    fn pick_format(card: &Card, crtc: crtc::Handle) -> Result<Format, String> {
        let _ = card.set_client_capability(ClientCapability::UniversalPlanes, true);
        let (Ok(res), Ok(planes)) = (card.resource_handles(), card.plane_handles()) else {
            return Ok(Format::Xrgb8888);
        };
        let mut offered: Vec<u32> = vec![];
        for p in planes {
            let Ok(info) = card.get_plane(p) else { continue };
            if res.filter_crtcs(info.possible_crtcs()).contains(&crtc) {
                offered.extend_from_slice(info.formats());
            }
        }
        if offered.is_empty() {
            return Ok(Format::Xrgb8888);
        }
        for (fmt, cc) in [
            (Format::Xrgb8888, DrmFourcc::Xrgb8888),
            (Format::Xbgr8888, DrmFourcc::Xbgr8888),
            (Format::Rgb565, DrmFourcc::Rgb565),
        ] {
            if offered.contains(&(cc as u32)) {
                return Ok(fmt);
            }
        }
        let names: Vec<String> = offered
            .iter()
            .map(|f| DrmFourcc::try_from(*f).map(|c| format!("{c:?}")).unwrap_or(format!("{f:#x}")))
            .collect();
        Err(format!("the display offers none of XRGB8888, XBGR8888, RGB565 (it has: {})", names.join(" ")))
    }

    fn fourcc(f: Format) -> DrmFourcc {
        match f {
            Format::Xrgb8888 => DrmFourcc::Xrgb8888,
            Format::Xbgr8888 => DrmFourcc::Xbgr8888,
            Format::Rgb565 => DrmFourcc::Rgb565,
        }
    }

    /// Gives the CRTC back as it was when dropped, also on an error or a
    /// panic in the loop (a CRTC that was off is turned off).
    struct Restore<'a> {
        card: &'a Card,
        crtc: crtc::Handle,
        con: connector::Handle,
        saved: Option<crtc::Info>,
    }
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            match self.saved.as_ref().filter(|c| c.mode().is_some() && c.framebuffer().is_some()) {
                Some(c) => {
                    let _ = self.card.set_crtc(self.crtc, c.framebuffer(), c.position(), &[self.con], c.mode());
                }
                None => {
                    let _ = self.card.set_crtc(self.crtc, None, (0, 0), &[], None);
                }
            }
        }
    }

    /// A connected connector, its mode and a CRTC that can drive it.
    struct Output {
        con: connector::Info,
        mode: Mode,
        crtc: crtc::Handle,
    }

    fn open(path: &Path) -> Result<Card, String> {
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Card(f))
    }

    fn find_output(card: &Card, want: Option<(u32, u32)>) -> Result<Output, String> {
        let res = card.resource_handles().map_err(|e| format!("not a KMS device: {e}"))?;
        let mut missing = vec![];
        for &h in res.connectors() {
            let Ok(con) = card.get_connector(h, true) else { continue };
            if con.state() != connector::State::Connected || con.modes().is_empty() {
                continue;
            }
            let mode = match want {
                // of the modes of that size, the preferred one, else the
                // highest refresh rate
                Some((w, h)) => con
                    .modes()
                    .iter()
                    .filter(|m| (m.size().0 as u32, m.size().1 as u32) == (w, h))
                    .max_by_key(|m| (m.mode_type().contains(ModeTypeFlags::PREFERRED), m.vrefresh()))
                    .copied(),
                None => con
                    .modes()
                    .iter()
                    .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
                    .or(con.modes().first())
                    .copied(),
            };
            let Some(mode) = mode else {
                let mut have: Vec<String> =
                    con.modes().iter().map(|m| format!("{}x{}", m.size().0, m.size().1)).collect();
                have.dedup();
                missing.push(format!("{:?}: {}", con.interface(), have.join(" ")));
                continue;
            };
            // the CRTC of the current encoder, else one the encoders allow,
            // preferring one that drives nothing (not another display)
            let current = con.current_encoder().and_then(|e| card.get_encoder(e).ok()).and_then(|e| e.crtc());
            let possible: Vec<crtc::Handle> = con
                .encoders()
                .iter()
                .filter_map(|&e| card.get_encoder(e).ok())
                .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
                .collect();
            let free = possible.iter().copied().find(|&c| card.get_crtc(c).is_ok_and(|i| i.mode().is_none()));
            let crtc = current.or(free).or(possible.first().copied());
            if let Some(crtc) = crtc {
                return Ok(Output { con, mode, crtc });
            }
        }
        if let (Some((w, h)), false) = (want, missing.is_empty()) {
            return Err(format!("no mode {w}x{h} on a connected display; modes: {}", missing.join("; ")));
        }
        Err("no connected display".into())
    }

    fn pick(opts: &Options) -> Result<(Card, Output, PathBuf), String> {
        if let Some(p) = &opts.device {
            let card = open(p)?;
            let out = find_output(&card, opts.mode)?;
            return Ok((card, out, p.clone()));
        }
        let mut errors = vec![];
        let mut cards: Vec<PathBuf> = std::fs::read_dir("/dev/dri")
            .map_err(|e| format!("/dev/dri: {e} (no DRM devices)"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("card")))
            .collect();
        cards.sort();
        for p in cards {
            match open(&p).and_then(|c| find_output(&c, opts.mode).map(|o| (c, o))) {
                Ok((c, o)) => return Ok((c, o, p)),
                Err(e) => errors.push(format!("{}: {e}", p.display())),
            }
        }
        Err(format!("no usable display: {}", errors.join("; ")))
    }

    struct Frame {
        db: DumbBuffer,
        fb: framebuffer::Handle,
    }

    /// Runs `ui` on the display until `opts.frames` frames were presented or
    /// a signal stops it; returns a JSON line with what was measured.
    pub fn run(ui: &mut Ui, opts: &Options) -> Result<String, String> {
        // a stop of an earlier run in this process does not end this one
        STOP.store(false, Ordering::SeqCst);
        let (card, out, path) = pick(opts)?;
        card.acquire_master_lock()
            .map_err(|e| format!("{}: cannot take the display ({e}); is a compositor running?", path.display()))?;
        let (dw, dh) = (out.mode.size().0 as u32, out.mode.size().1 as u32);
        let (tw, th) = crate::kms::turned(opts.rotation, dw, dh);
        if ui.fills() {
            ui.set_display(tw as f64, th as f64).map_err(|e| glidepane_lang::errors_json(&e))?;
        }
        let (lw, lh) = ui.size();
        let k = crate::kms::choose_scale(opts.scale, lw, lh, opts.rotation, dw, dh);
        if !ui.set_scale(k) {
            return Err(format!("scale {k}: 1/16..16"));
        }
        let (sw, sh) = (ui.scene().width, ui.scene().height);
        let at = place(sw, sh, opts.rotation, dw, dh).ok_or_else(|| {
            format!("the screen ({sw}x{sh}, turned {:?}) does not fit the mode {dw}x{dh}", opts.rotation)
        })?;
        let saved = card.get_crtc(out.crtc).ok();
        let fmt = pick_format(&card, out.crtc)?;

        let mut frames = Vec::new();
        for _ in 0..2 {
            let mut db = card
                .create_dumb_buffer((dw, dh), fourcc(fmt), fmt.bytes() as u32 * 8)
                .map_err(|e| format!("dumb buffer ({fmt:?}): {e}"))?;
            card.map_dumb_buffer(&mut db).map_err(|e| e.to_string())?.fill(0);
            let fb = card
                .add_planar_framebuffer(&Planar(&db), FbCmd2Flags::empty())
                .map_err(|e| format!("framebuffer ({fmt:?}): {e}"))?;
            frames.push(Frame { db, fb });
        }

        catch_signals();

        let inputs =
            if opts.no_input { crate::input::Devices::none() } else { crate::input::Devices::open(&opts.input) };
        for (p, kind) in inputs.list() {
            eprintln!("glidepane run: input {p} ({kind})");
        }
        let map = crate::input::Mapping {
            panel: opts.touch_rotation,
            display: (dw, dh),
            at,
            rotation: opts.rotation,
            screen: (sw, sh),
        };
        let mut input = Input { devs: inputs, map, actions: 0 };
        let mut control = opts.control.clone().map(Control::new).transpose()?;
        let restore = Restore { card: &card, crtc: out.crtc, con: out.con.handle(), saved };
        let result = present_loop(&card, &out, &mut frames, ui, opts, at, fmt, &mut input, control.as_mut());
        // give the display back as it was
        drop(restore);
        let grab = opts.grab.as_ref().map(|p| -> Result<(), String> {
            let f = &mut frames[result.as_ref().map(|r| r.front).unwrap_or(0)];
            let pitch = f.db.pitch() as usize;
            let map = card.map_dumb_buffer(&mut f.db).map_err(|e| e.to_string())?;
            let pm = grab(&map, pitch, sw, sh, opts.rotation, at, fmt);
            std::fs::write(p, pm.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        });
        for f in frames {
            let _ = card.destroy_framebuffer(f.fb);
            let _ = card.destroy_dumb_buffer(f.db);
        }
        let _ = card.release_master_lock();
        let r = result?;
        if let Some(g) = grab {
            g?;
        }
        Ok(format!(
            "{{\"mode\":\"kms\",\"device\":\"{}\",\"connector\":\"{:?}\",\"display\":[{dw},{dh}],\"refresh_hz\":{},\"format\":\"{fmt:?}\",\"screen\":[{sw},{sh}],\"rotation\":{},\"frames\":{},\"render\":{},\"copy\":{},\"interval\":{},\"first_frame_ms\":{:.1},\"input_actions\":{},\"values\":{}}}",
            path.display(),
            out.con.interface(),
            out.mode.vrefresh(),
            match opts.rotation {
                Rotation::R0 => 0,
                Rotation::R90 => 90,
                Rotation::R180 => 180,
                Rotation::R270 => 270,
            },
            r.frames,
            stats(r.render),
            stats(r.copy),
            stats(r.interval),
            r.first_frame_ms,
            input.actions,
            ui.values_json()
        ))
    }

    /// Input devices and where their touches land on the screen.
    struct Input {
        devs: crate::input::Devices,
        map: crate::input::Mapping,
        actions: u64,
    }

    impl Input {
        /// Hands waiting input to `ui`; prints the events the screen emits.
        fn apply(&mut self, ui: &mut Ui, now_ms: f64) {
            use crate::input::Action;
            let actions = self.devs.poll();
            if !actions.is_empty() {
                ui.at(now_ms);
            }
            for a in actions {
                self.actions += 1;
                match a {
                    Action::Pointer { x, y, down } => {
                        let (x, y) = self.map.to_screen(x, y);
                        let k = ui.scale();
                        ui.pointer(x / k, y / k, down);
                    }
                    Action::Leave => ui.pointer(-1e6, -1e6, false),
                    // the keyboard is grabbed, so the console never sees
                    // Ctrl+C: it stops Glidepane here
                    Action::Key(k) if k == "Ctrl+c" => STOP.store(true, Ordering::SeqCst),
                    Action::Key(k) => ui.key_down(&k),
                    Action::KeyRepeat(k) => ui.key_repeat(&k),
                    Action::KeyUp(k) => ui.key_up(&k),
                }
            }
            emit(ui);
        }
    }

    /// Prints the events the screen emitted, one line each.
    fn emit(ui: &mut Ui) {
        for (e, v) in ui.take_emitted() {
            say(&crate::control::event_line(ui, &e, &v));
        }
    }

    /// Longest time spent on control lines before the next frame.
    const CONTROL_MS: f64 = 4.0;

    /// Control lines from stdin (`--stdin`).
    struct Control {
        rx: std::sync::mpsc::Receiver<Result<String, String>>,
        wake: i32,
        allowed: Vec<std::path::PathBuf>,
        line: u64,
    }

    impl Control {
        fn new(allowed: Vec<std::path::PathBuf>) -> Result<Control, String> {
            let mut fds = [0i32; 2];
            if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) } != 0 {
                return Err(format!("pipe: {}", std::io::Error::last_os_error()));
            }
            let w = fds[1];
            let rx = crate::control::read_stdin(move || unsafe {
                libc::write(w, b"x".as_ptr().cast(), 1);
            });
            Ok(Control { rx, wake: fds[0], allowed, line: 0 })
        }

        /// Applies the lines that came; prints an error line for each that
        /// failed, and the events. Stops after [`CONTROL_MS`]: a program that
        /// writes without a pause must not keep the screen from being drawn
        /// (the rest waits for the next pass).
        fn apply(&mut self, ui: &mut Ui, now_ms: f64) {
            let mut b = [0u8; 256];
            while unsafe { libc::read(self.wake, b.as_mut_ptr().cast(), b.len()) } > 0 {}
            let mut first = true;
            let t0 = std::time::Instant::now();
            while t0.elapsed().as_secs_f64() * 1e3 < CONTROL_MS
                && let Ok(item) = self.rx.try_recv()
            {
                self.line += 1;
                if first {
                    ui.at(now_ms);
                    first = false;
                }
                if let Err(e) = item.and_then(|l| crate::control::apply(ui, &l, &self.allowed)) {
                    say(&crate::control::error_line(self.line, &e));
                }
            }
            emit(ui);
        }
    }

    struct Ran {
        frames: u64,
        front: usize,
        render: Samples,
        copy: Samples,
        interval: Samples,
        first_frame_ms: f64,
    }

    /// Frame times for the report: the latest SAMPLES (about 18 minutes at
    /// 60 Hz) and the largest ever, so a kiosk running for days keeps a fixed
    /// amount of memory.
    #[derive(Default)]
    struct Samples {
        v: Vec<f64>,
        next: usize,
        max: f64,
    }

    const SAMPLES: usize = 1 << 16;

    impl Samples {
        fn push(&mut self, x: f64) {
            self.max = self.max.max(x);
            if self.v.len() < SAMPLES {
                self.v.push(x);
            } else {
                self.v[self.next] = x;
            }
            self.next = (self.next + 1) % SAMPLES;
        }
    }

    #[cfg(test)]
    #[test]
    fn samples_keep_a_fixed_size_and_the_max() {
        let mut s = Samples::default();
        for i in 0..SAMPLES + 1000 {
            s.push(if i == 5 { 99.0 } else { 1.0 });
        }
        assert_eq!(s.v.len(), SAMPLES);
        assert!(stats(s).contains("\"max_ms\":99.000"));
    }

    /// Reads the waiting DRM events; the number of page flips among them.
    fn flip_events(card: &Card) -> Result<u32, String> {
        match card.receive_events() {
            Ok(events) => Ok(events.filter(|e| matches!(e, Event::PageFlip(_))).count() as u32),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => Ok(0),
            Err(e) => Err(format!("drm events: {e}")),
        }
    }

    /// Waits until one of `fds` can be read, a signal arrives or `ms` pass.
    /// True when an fd is ready.
    fn wait(fds: &[i32], ms: i32) -> bool {
        let mut p: Vec<libc::pollfd> =
            fds.iter().map(|&fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
        if p.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(ms as u64));
            return false;
        }
        unsafe { libc::poll(p.as_mut_ptr(), p.len() as _, ms) > 0 }
    }

    #[allow(clippy::too_many_arguments)]
    fn present_loop(
        card: &Card,
        out: &Output,
        frames: &mut [Frame],
        ui: &mut Ui,
        opts: &Options,
        at: (u32, u32),
        fmt: Format,
        input: &mut Input,
        mut control: Option<&mut Control>,
    ) -> Result<Ran, String> {
        use std::os::fd::AsRawFd;
        let drm_fd = card.0.as_raw_fd();
        // false once the driver refused a page flip: then each frame is a
        // mode set, paced by a frame-long wait
        let mut flips = true;
        // flips asked for whose event has not come yet (one, after a vblank
        // that did not come within 1 s)
        let mut pending: u32 = 0;
        let start = Instant::now();
        let mut cpu = CpuRenderer::new(Fonts::inter()?, 0);
        let (sw, sh) = (ui.scene().width, ui.scene().height);
        let mut pm = Pixmap::new(sw, sh);
        let full = ui.scene().full_rect();
        let mut ran = Ran {
            frames: 0,
            front: 0,
            render: Samples::default(),
            copy: Samples::default(),
            interval: Samples::default(),
            first_frame_ms: 0.0,
        };
        // damage each back buffer still lacks (it last showed an older frame)
        let mut owed: [Vec<IRect>; 2] = [vec![full], vec![full]];
        let mut back = 0;
        let mut last_flip: Option<Instant> = None;
        ui.frame(0.0);
        let mut damage = vec![full];
        let mut modeset = true;
        loop {
            if STOP.load(Ordering::SeqCst)
                || opts.frames.is_some_and(|n| ran.frames >= n)
                || opts.seconds.is_some_and(|s| start.elapsed().as_secs_f64() >= s)
            {
                return Ok(ran);
            }
            if damage.is_empty() {
                // nothing moved: wait up to a frame (input wakes us sooner)
                let mut fds = input.devs.fds();
                fds.extend(control.as_ref().map(|c| c.wake));
                wait(&fds, 16);
                input.apply(ui, start.elapsed().as_secs_f64() * 1e3);
                if let Some(c) = control.as_deref_mut() {
                    c.apply(ui, start.elapsed().as_secs_f64() * 1e3);
                }
                let now = start.elapsed().as_secs_f64() * 1e3;
                damage = ui.frame(now);
                last_flip = None; // an idle gap is not a frame interval
                continue;
            }
            let t0 = Instant::now();
            cpu.render(ui.scene(), &mut pm, &damage);
            let t1 = Instant::now();
            owed[0].extend(damage.iter().copied());
            owed[1].extend(damage.iter().copied());
            let f = &mut frames[back];
            let pitch = f.db.pitch() as usize;
            {
                let mut map = card.map_dumb_buffer(&mut f.db).map_err(|e| e.to_string())?;
                for r in owed[back].drain(..) {
                    blit(&pm, r, &mut map, pitch, opts.rotation, at, fmt);
                }
            }
            let t2 = Instant::now();
            if modeset {
                card.set_crtc(out.crtc, Some(f.fb), (0, 0), &[out.con.handle()], Some(out.mode))
                    .map_err(|e| format!("mode set: {e}"))?;
                modeset = false;
                ran.first_frame_ms = start.elapsed().as_secs_f64() * 1e3;
                // a line for whoever started us (start-up measurement)
                say("{\"first_frame\":true}");
            } else if flips {
                // a late event of an earlier flip, if it came meanwhile
                if pending > 0 && wait(&[drm_fd], 0) {
                    pending -= flip_events(card)?.min(pending);
                }
                match card.page_flip(out.crtc, f.fb, PageFlipFlags::EVENT, None) {
                    Err(e) if e.raw_os_error() == Some(libc::EBUSY) => {
                        // an earlier flip is still pending (its vblank never
                        // came): show this frame by setting the mode instead
                        card.set_crtc(out.crtc, Some(f.fb), (0, 0), &[out.con.handle()], Some(out.mode))
                            .map_err(|e| format!("mode set: {e}"))?;
                    }
                    Err(e) => {
                        if !matches!(e.raw_os_error(), Some(libc::EINVAL | libc::EOPNOTSUPP)) {
                            return Err(format!("page flip: {e}"));
                        }
                        eprintln!("glidepane run: page flip not supported ({e}); setting the mode each frame");
                        flips = false;
                        card.set_crtc(out.crtc, Some(f.fb), (0, 0), &[out.con.handle()], Some(out.mode))
                            .map_err(|e| format!("mode set: {e}"))?;
                    }
                    Ok(()) => {
                        pending += 1;
                        // wait for the flip (vblank): until no flip is pending,
                        // so a late event of an earlier one does not count for
                        // this one; a signal ends the wait, and a flip that
                        // never comes (display unplugged) after 1 s
                        let asked = Instant::now();
                        while pending > 0 && !STOP.load(Ordering::SeqCst) {
                            if asked.elapsed().as_millis() > 1000 {
                                eprintln!("glidepane run: no vblank for 1 s (display gone?); going on");
                                break;
                            }
                            if wait(&[drm_fd], 100) {
                                pending -= flip_events(card)?.min(pending);
                            }
                        }
                    }
                }
            } else {
                card.set_crtc(out.crtc, Some(f.fb), (0, 0), &[out.con.handle()], Some(out.mode))
                    .map_err(|e| format!("mode set: {e}"))?;
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            let now = Instant::now();
            if let Some(l) = last_flip {
                ran.interval.push((now - l).as_secs_f64() * 1e3);
            }
            last_flip = Some(now);
            ran.render.push((t1 - t0).as_secs_f64() * 1e3);
            ran.copy.push((t2 - t1).as_secs_f64() * 1e3);
            ran.frames += 1;
            ran.front = back;
            back = 1 - back;
            input.apply(ui, start.elapsed().as_secs_f64() * 1e3);
            if let Some(c) = control.as_deref_mut() {
                c.apply(ui, start.elapsed().as_secs_f64() * 1e3);
            }
            damage = ui.frame(start.elapsed().as_secs_f64() * 1e3);
        }
    }

    fn stats(s: Samples) -> String {
        let mut v = s.v;
        if v.is_empty() {
            return "null".into();
        }
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
        format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), s.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3x2 screen with distinct pixels: (x, y) has R = x, G = y.
    fn screen() -> Pixmap {
        let mut pm = Pixmap::new(3, 2);
        for y in 0..2 {
            for x in 0..3 {
                let i = (y * 3 + x) as usize * 4;
                pm.data[i..i + 4].copy_from_slice(&[x as u8 * 10 + 1, y as u8 * 10 + 1, 7, 255]);
            }
        }
        pm
    }

    #[test]
    fn blit_then_grab_is_the_screen_in_every_rotation() {
        let src = screen();
        for d in [0, 90, 180, 270] {
            let rot = Rotation::from_degrees(d).unwrap();
            let at = place(3, 2, rot, 8, 6).unwrap();
            let pitch = 8 * 4 + 8; // rows may be padded
            let mut buf = vec![0u8; pitch * 6];
            blit(&src, IRect { x: 0, y: 0, w: 3, h: 2 }, &mut buf, pitch, rot, at, Format::Xrgb8888);
            let back = grab(&buf, pitch, 3, 2, rot, at, Format::Xrgb8888);
            assert_eq!(back.data, src.data, "{d} degrees");
            // pixels outside the turned screen stay untouched
            let (tw, th) = rot.turned(3, 2);
            let written = buf.as_chunks::<4>().0.iter().filter(|p| p[3] == 0xff).count();
            assert_eq!(written, (tw * th) as usize, "{d} degrees");
        }
    }

    #[test]
    fn rotation_turns_clockwise() {
        let src = screen();
        let pitch = 2 * 4;
        let mut buf = vec![0u8; pitch * 3];
        blit(&src, IRect { x: 0, y: 0, w: 3, h: 2 }, &mut buf, pitch, Rotation::R90, (0, 0), Format::Xrgb8888);
        // the screen's top-left pixel (0, 0) is at the top right after 90 degrees
        assert_eq!(&buf[4..8], &[7, 1, 1, 0xff]);
        // its bottom-left (0, 1) is at the top left
        assert_eq!(&buf[0..4], &[7, 11, 1, 0xff]);
    }

    #[test]
    fn a_damaged_rect_copies_only_itself() {
        let src = screen();
        let pitch = 3 * 4;
        let mut buf = vec![0u8; pitch * 2];
        blit(&src, IRect { x: 1, y: 1, w: 1, h: 1 }, &mut buf, pitch, Rotation::R0, (0, 0), Format::Xrgb8888);
        assert_eq!(buf.as_chunks::<4>().0.iter().filter(|p| p[3] == 0xff).count(), 1);
        assert_eq!(&buf[(3 + 1) * 4..(3 + 1) * 4 + 4], &[7, 11, 11, 0xff]);
    }

    #[test]
    fn place_centres_and_refuses_what_does_not_fit() {
        assert_eq!(place(800, 480, Rotation::R0, 1024, 768), Some((112, 144)));
        assert_eq!(choose_scale(Scale::Auto, 800.0, 480.0, Rotation::R0, 1024, 768), 1.0);
        assert_eq!(choose_scale(Scale::Auto, 800.0, 480.0, Rotation::R0, 640, 480), 0.8);
        assert_eq!(choose_scale(Scale::Fit, 800.0, 480.0, Rotation::R0, 1600, 1200), 2.0);
        assert_eq!(choose_scale(Scale::Fit, 800.0, 480.0, Rotation::R90, 960, 1600), 2.0);
        assert_eq!(choose_scale(Scale::Fixed(1.5), 800.0, 480.0, Rotation::R0, 10, 10), 1.5);
        assert_eq!(place(800, 480, Rotation::R90, 1024, 768), None);
        assert_eq!(place(480, 800, Rotation::R90, 1024, 768), Some((112, 144)));
    }

    #[test]
    fn other_formats_round_trip() {
        let src = screen();
        for (fmt, bp) in [(Format::Xbgr8888, 4), (Format::Rgb565, 2)] {
            let pitch = 3 * bp + 2;
            let mut buf = vec![0u8; pitch * 2];
            blit(&src, IRect { x: 0, y: 0, w: 3, h: 2 }, &mut buf, pitch, Rotation::R0, (0, 0), fmt);
            let back = grab(&buf, pitch, 3, 2, Rotation::R0, (0, 0), fmt);
            for (a, b) in back.data.iter().zip(&src.data) {
                // 565 keeps 5 or 6 bits per channel
                assert!((*a as i32 - *b as i32).abs() <= 8, "{fmt:?}: {a} vs {b}");
            }
        }
        // XBGR8888 is R, G, B, X in memory
        let mut buf = vec![0u8; 12];
        blit(&src, IRect { x: 0, y: 0, w: 1, h: 1 }, &mut buf, 12, Rotation::R0, (0, 0), Format::Xbgr8888);
        assert_eq!(&buf[0..4], &[1, 1, 7, 0xff]);
    }
}
