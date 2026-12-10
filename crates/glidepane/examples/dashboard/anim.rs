//! Frame recording for bench/animations (phase-1/07): with `ANIM_SECONDS`
//! set, the window prints every frame it drew and exits. Kept out of gp.rs so
//! the dashboard's own code stays countable (scripts/count_gp_lines.py).

use std::time::Instant;

/// The step interval of bench/animations: `step` + 1 this often.
pub const ANIM_STEP_MS: f64 = 1500.0;

/// Frame records of a window run.
pub struct Recorder {
    pub start: Instant,
    pub seconds: f64,
    /// No damage since the last frame: nothing changed on screen.
    pub idle: bool,
    /// Every frame: (ms since start, render ms, 1 if a tick with nothing to
    /// draw came before it); bench/animations/run.py applies the same rule to
    /// every toolkit from these.
    pub frames: Vec<(f64, f64, u8)>,
}

impl Recorder {
    /// A recorder if `ANIM_SECONDS` is set.
    pub fn from_env(start: Instant) -> Option<Self> {
        let seconds = std::env::var("ANIM_SECONDS").ok()?.parse().ok()?;
        Some(Self { start, seconds, idle: true, frames: vec![] })
    }

    /// Records a drawn frame; true once the time is up (the JSON line is printed).
    pub fn frame(&mut self, render_ms: f64, screen: &str) -> bool {
        let t = self.start.elapsed().as_secs_f64() * 1e3;
        self.frames.push((t, render_ms, self.idle as u8));
        self.idle = false;
        if t < self.seconds * 1e3 {
            return false;
        }
        let list: Vec<String> = self.frames.iter().map(|(t, r, i)| format!("[{t:.3},{r:.3},{i}]")).collect();
        println!(
            "{{\"mode\":\"anim\",\"toolkit\":\"glidepane\",\"screen\":\"{screen}\",\"frames\":[{}]}}",
            list.join(",")
        );
        true
    }
}
