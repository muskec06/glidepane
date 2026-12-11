//! Direct DRM/KMS output (phase-3/02): a `.gp` screen on a display without a
//! compositor. Two dumb buffers (XRGB8888) are flipped on vblank; the CPU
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

/// Copies `rect` of `src` (RGBA) into an XRGB8888 buffer (little endian:
/// B, G, R, X) with `pitch` bytes per row, turned by `rot` and placed at `at`.
pub fn blit(src: &Pixmap, rect: IRect, dst: &mut [u8], pitch: usize, rot: Rotation, at: (u32, u32)) {
    let (w, h) = (src.width, src.height);
    let x1 = (rect.x + rect.w).min(w);
    let y1 = (rect.y + rect.h).min(h);
    for y in rect.y.min(h)..y1 {
        let row = (y * w) as usize * 4;
        if rot == Rotation::R0 {
            // the common case: one run per row
            let o = (at.1 + y) as usize * pitch + (at.0 + rect.x) as usize * 4;
            let s = &src.data[row + rect.x as usize * 4..row + x1 as usize * 4];
            for (d, p) in dst[o..o + s.len()].chunks_exact_mut(4).zip(s.chunks_exact(4)) {
                d.copy_from_slice(&[p[2], p[1], p[0], 0xff]);
            }
            continue;
        }
        for x in rect.x.min(w)..x1 {
            let p = &src.data[row + x as usize * 4..row + x as usize * 4 + 4];
            let (tx, ty) = rot.map(x, y, w, h);
            let o = (at.1 + ty) as usize * pitch + (at.0 + tx) as usize * 4;
            dst[o..o + 4].copy_from_slice(&[p[2], p[1], p[0], 0xff]);
        }
    }
}

/// Reads the screen back from an XRGB8888 buffer (the inverse of `blit` over
/// the whole screen): what the display shows, as RGBA.
pub fn grab(dst: &[u8], pitch: usize, w: u32, h: u32, rot: Rotation, at: (u32, u32)) -> Pixmap {
    let mut pm = Pixmap::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (tx, ty) = rot.map(x, y, w, h);
            let o = (at.1 + ty) as usize * pitch + (at.0 + tx) as usize * 4;
            let i = (y * w + x) as usize * 4;
            pm.data[i..i + 4].copy_from_slice(&[dst[o + 2], dst[o + 1], dst[o], 0xff]);
        }
    }
    pm
}

/// Options of `glidepane run`.
#[derive(Clone, Debug)]
pub struct Options {
    /// DRM device; None: the first /dev/dri/cardN with a connected display.
    pub device: Option<std::path::PathBuf>,
    /// Display mode `(w, h)`; None: the connector's preferred mode.
    pub mode: Option<(u32, u32)>,
    pub rotation: Rotation,
    /// Stop after this many presented frames (tests, benches); None: until
    /// SIGINT or SIGTERM.
    pub frames: Option<u64>,
    /// Stop after this many seconds; None: no limit.
    pub seconds: Option<f64>,
    /// Write what the display shows at the end (the screen area) as PNG.
    pub grab: Option<std::path::PathBuf>,
    /// Input devices; empty: every touch screen and keyboard found
    /// (phase-3/03).
    pub input: Vec<std::path::PathBuf>,
    /// Read no input devices.
    pub no_input: bool,
    /// How the touch panel is turned against the display, clockwise.
    pub touch_rotation: Rotation,
}

#[cfg(target_os = "linux")]
pub use device::run;

#[cfg(target_os = "linux")]
mod device {
    use super::*;
    use crate::ui::Ui;
    use drm::Device as _;
    use drm::buffer::{Buffer, DrmFourcc};
    use drm::control::{
        Device as ControlDevice, Event, Mode, ModeTypeFlags, PageFlipFlags, connector, crtc, dumbbuffer::DumbBuffer,
        framebuffer,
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
        for &h in res.connectors() {
            let Ok(con) = card.get_connector(h, true) else { continue };
            if con.state() != connector::State::Connected || con.modes().is_empty() {
                continue;
            }
            let mode = match want {
                Some((w, h)) => con.modes().iter().find(|m| m.size() == (w as u16, h as u16)).copied(),
                None => con
                    .modes()
                    .iter()
                    .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
                    .or(con.modes().first())
                    .copied(),
            };
            let Some(mode) = mode else {
                let have: Vec<String> = con.modes().iter().map(|m| format!("{}x{}", m.size().0, m.size().1)).collect();
                return Err(format!(
                    "no mode {:?} on {:?}; modes: {}",
                    want.unwrap_or_default(),
                    con.interface(),
                    have.join(" ")
                ));
            };
            // the CRTC of the current encoder, else any the encoders allow
            let current = con.current_encoder().and_then(|e| card.get_encoder(e).ok()).and_then(|e| e.crtc());
            let crtc = current.or_else(|| {
                con.encoders()
                    .iter()
                    .filter_map(|&e| card.get_encoder(e).ok())
                    .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
                    .next()
            });
            if let Some(crtc) = crtc {
                return Ok(Output { con, mode, crtc });
            }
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
        let (card, out, path) = pick(opts)?;
        card.acquire_master_lock()
            .map_err(|e| format!("{}: cannot take the display ({e}); is a compositor running?", path.display()))?;
        let (dw, dh) = (out.mode.size().0 as u32, out.mode.size().1 as u32);
        let (sw, sh) = (ui.scene().width, ui.scene().height);
        let at = place(sw, sh, opts.rotation, dw, dh).ok_or_else(|| {
            format!("the screen ({sw}x{sh}, turned {:?}) does not fit the mode {dw}x{dh}", opts.rotation)
        })?;
        let saved = card.get_crtc(out.crtc).ok();

        let mut frames = Vec::new();
        for _ in 0..2 {
            let mut db =
                card.create_dumb_buffer((dw, dh), DrmFourcc::Xrgb8888, 32).map_err(|e| format!("dumb buffer: {e}"))?;
            card.map_dumb_buffer(&mut db).map_err(|e| e.to_string())?.fill(0);
            let fb = card.add_framebuffer(&db, 24, 32).map_err(|e| format!("framebuffer: {e}"))?;
            frames.push(Frame { db, fb });
        }

        unsafe {
            libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
            libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        }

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
        let result = present_loop(&card, &out, &mut frames, ui, opts, at, &mut input);

        // give the display back as it was
        if let Some(c) = saved {
            let _ = card.set_crtc(out.crtc, c.framebuffer(), c.position(), &[out.con.handle()], c.mode());
        }
        let grab = opts.grab.as_ref().map(|p| -> Result<(), String> {
            let f = &mut frames[result.as_ref().map(|r| r.front).unwrap_or(0)];
            let pitch = f.db.pitch() as usize;
            let map = card.map_dumb_buffer(&mut f.db).map_err(|e| e.to_string())?;
            let pm = grab(&map, pitch, sw, sh, opts.rotation, at);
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
            "{{\"mode\":\"kms\",\"device\":\"{}\",\"connector\":\"{:?}\",\"display\":[{dw},{dh}],\"refresh_hz\":{},\"screen\":[{sw},{sh}],\"rotation\":{},\"frames\":{},\"render\":{},\"copy\":{},\"interval\":{},\"first_frame_ms\":{:.1},\"input_actions\":{},\"values\":{}}}",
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
        fn apply(&mut self, ui: &mut Ui) {
            use crate::input::Action;
            for a in self.devs.poll() {
                self.actions += 1;
                match a {
                    Action::Pointer { x, y, down } => {
                        let (x, y) = self.map.to_screen(x, y);
                        ui.pointer(x, y, down);
                    }
                    Action::Leave => ui.pointer(-1e6, -1e6, false),
                    Action::Key(k) => ui.key(&k),
                }
            }
            for e in ui.take_events() {
                println!("{{\"event\":\"{e}\"}}");
            }
        }
    }

    struct Ran {
        frames: u64,
        front: usize,
        render: Vec<f64>,
        copy: Vec<f64>,
        interval: Vec<f64>,
        first_frame_ms: f64,
    }

    fn present_loop(
        card: &Card,
        out: &Output,
        frames: &mut [Frame],
        ui: &mut Ui,
        opts: &Options,
        at: (u32, u32),
        input: &mut Input,
    ) -> Result<Ran, String> {
        let start = Instant::now();
        let mut cpu = CpuRenderer::new(Fonts::inter()?, 0);
        let (sw, sh) = (ui.scene().width, ui.scene().height);
        let mut pm = Pixmap::new(sw, sh);
        let full = ui.scene().full_rect();
        let mut ran = Ran { frames: 0, front: 0, render: vec![], copy: vec![], interval: vec![], first_frame_ms: 0.0 };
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
                // nothing moved: wait a frame and look again
                std::thread::sleep(std::time::Duration::from_millis(16));
                input.apply(ui);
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
                    blit(&pm, r, &mut map, pitch, opts.rotation, at);
                }
            }
            let t2 = Instant::now();
            if modeset {
                card.set_crtc(out.crtc, Some(f.fb), (0, 0), &[out.con.handle()], Some(out.mode))
                    .map_err(|e| format!("mode set: {e}"))?;
                modeset = false;
                ran.first_frame_ms = start.elapsed().as_secs_f64() * 1e3;
                // a line for whoever started us (start-up measurement, phase-3/04)
                println!("{{\"first_frame\":true}}");
            } else {
                card.page_flip(out.crtc, f.fb, PageFlipFlags::EVENT, None).map_err(|e| format!("page flip: {e}"))?;
                // wait for the flip (vblank); a signal ends the wait early
                'wait: loop {
                    match card.receive_events() {
                        Ok(events) => {
                            for e in events {
                                if let Event::PageFlip(_) = e {
                                    break 'wait;
                                }
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                            if STOP.load(Ordering::SeqCst) {
                                break 'wait;
                            }
                        }
                        Err(e) => return Err(format!("drm events: {e}")),
                    }
                }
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
            input.apply(ui);
            damage = ui.frame(start.elapsed().as_secs_f64() * 1e3);
        }
    }

    fn stats(mut v: Vec<f64>) -> String {
        if v.is_empty() {
            return "null".into();
        }
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
        format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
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
            blit(&src, IRect { x: 0, y: 0, w: 3, h: 2 }, &mut buf, pitch, rot, at);
            let back = grab(&buf, pitch, 3, 2, rot, at);
            assert_eq!(back.data, src.data, "{d} degrees");
            // pixels outside the turned screen stay untouched
            let (tw, th) = rot.turned(3, 2);
            let written = buf.chunks_exact(4).filter(|p| p[3] == 0xff).count();
            assert_eq!(written, (tw * th) as usize, "{d} degrees");
        }
    }

    #[test]
    fn rotation_turns_clockwise() {
        let src = screen();
        let pitch = 2 * 4;
        let mut buf = vec![0u8; pitch * 3];
        blit(&src, IRect { x: 0, y: 0, w: 3, h: 2 }, &mut buf, pitch, Rotation::R90, (0, 0));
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
        blit(&src, IRect { x: 1, y: 1, w: 1, h: 1 }, &mut buf, pitch, Rotation::R0, (0, 0));
        assert_eq!(buf.chunks_exact(4).filter(|p| p[3] == 0xff).count(), 1);
        assert_eq!(&buf[(3 + 1) * 4..(3 + 1) * 4 + 4], &[7, 11, 11, 0xff]);
    }

    #[test]
    fn place_centres_and_refuses_what_does_not_fit() {
        assert_eq!(place(800, 480, Rotation::R0, 1024, 768), Some((112, 144)));
        assert_eq!(place(800, 480, Rotation::R90, 1024, 768), None);
        assert_eq!(place(480, 800, Rotation::R90, 1024, 768), Some((112, 144)));
    }
}
