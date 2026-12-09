//! Deterministic animation: a clock that only moves when told, easing curves,
//! tweens and springs that drive `f64` signals.
//!
//! Springs integrate in fixed 1 ms steps, so a value at time t does not
//! depend on the frame times used to get there.

use crate::reactive::{Signal, Store};

/// Time in milliseconds; advanced explicitly (tests, headless) or from a
/// real clock by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clock {
    now_ms: f64,
}

impl Clock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn now(&self) -> f64 {
        self.now_ms
    }

    pub fn advance(&mut self, ms: f64) {
        self.now_ms += ms.max(0.0);
    }

    pub fn set(&mut self, ms: f64) {
        self.now_ms = self.now_ms.max(ms);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Easing {
    Linear,
    /// CSS `ease-in` (0.42, 0, 1, 1).
    EaseIn,
    /// CSS `ease-out` (0, 0, 0.58, 1).
    EaseOut,
    /// CSS `ease-in-out` (0.42, 0, 0.58, 1).
    EaseInOut,
    /// CSS `cubic-bezier(x1, y1, x2, y2)`.
    CubicBezier(f64, f64, f64, f64),
}

impl Easing {
    pub fn apply(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseIn => cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
            Easing::EaseOut => cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
            Easing::EaseInOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
            Easing::CubicBezier(a, b, c, d) => cubic_bezier(a, b, c, d, t),
        }
    }
}

/// y for the x = `t` on a CSS cubic Bézier from (0,0) to (1,1).
fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    let coord = |p1: f64, p2: f64, s: f64| {
        let u = 1.0 - s;
        3.0 * u * u * s * p1 + 3.0 * u * s * s * p2 + s * s * s
    };
    // bisection on x(s) = t; x is monotonic for x1, x2 in 0..1
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if coord(x1, x2, mid) < t { lo = mid } else { hi = mid }
    }
    coord(y1, y2, (lo + hi) / 2.0)
}

/// A damped spring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

impl Spring {
    /// Settles quickly with a small overshoot.
    pub const SNAPPY: Self = Self { stiffness: 300.0, damping: 22.0, mass: 1.0 };
    /// Visible bounce.
    pub const BOUNCY: Self = Self { stiffness: 180.0, damping: 10.0, mass: 1.0 };
    /// No overshoot (critically damped for mass 1).
    pub const SMOOTH: Self = Self { stiffness: 170.0, damping: 26.0, mass: 1.0 };

    /// One semi-implicit Euler step of `dt` seconds.
    fn step(&self, pos: &mut f64, vel: &mut f64, target: f64, dt: f64) {
        let force = -self.stiffness * (*pos - target) - self.damping * *vel;
        *vel += force / self.mass * dt;
        *pos += *vel * dt;
    }
}

#[derive(Clone, Debug)]
enum Motion {
    Tween { from: f64, to: f64, start: f64, duration: f64, easing: Easing },
    Spring { spring: Spring, pos: f64, vel: f64, target: f64, at_ms: f64 },
}

/// Drives signals over time. Call [`Animator::tick`] once per frame.
#[derive(Default)]
pub struct Animator {
    tracks: Vec<(Signal<f64>, Motion)>,
}

const STEP_MS: f64 = 1.0;
const REST: f64 = 1e-4;

impl Animator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Animates `s` from its current value to `to`, replacing any motion on it.
    pub fn tween(&mut self, store: &Store, s: Signal<f64>, to: f64, duration_ms: f64, easing: Easing, now: f64) {
        let from = *store.get(s);
        self.replace(s, Motion::Tween { from, to, start: now, duration: duration_ms.max(0.0), easing });
    }

    /// Moves `s` toward `target` with a spring; a spring already running on
    /// `s` keeps its velocity (retargeting is smooth).
    pub fn spring_to(&mut self, store: &Store, s: Signal<f64>, target: f64, spring: Spring, now: f64) {
        let current = self.tracks.iter().find(|(t, _)| t.id() == s.id()).map(|(_, m)| m.clone());
        let motion = match current {
            Some(Motion::Spring { pos, vel, at_ms, .. }) => Motion::Spring { spring, pos, vel, target, at_ms },
            _ => Motion::Spring { spring, pos: *store.get(s), vel: 0.0, target, at_ms: now },
        };
        self.replace(s, motion);
    }

    fn replace(&mut self, s: Signal<f64>, m: Motion) {
        self.tracks.retain(|(t, _)| t.id() != s.id());
        self.tracks.push((s, m));
    }

    pub fn is_active(&self) -> bool {
        !self.tracks.is_empty()
    }

    /// Writes every animated value for time `now`; finished motions end
    /// exactly on their target and are removed.
    pub fn tick(&mut self, store: &mut Store, now: f64) {
        self.tracks.retain_mut(|(s, m)| {
            let (value, done) = match m {
                Motion::Tween { from, to, start, duration, easing } => {
                    let t = if *duration == 0.0 { 1.0 } else { (now - *start) / *duration };
                    if t >= 1.0 { (*to, true) } else { (*from + (*to - *from) * easing.apply(t.max(0.0)), false) }
                }
                Motion::Spring { spring, pos, vel, target, at_ms } => {
                    while *at_ms + STEP_MS <= now {
                        spring.step(pos, vel, *target, STEP_MS / 1000.0);
                        *at_ms += STEP_MS;
                    }
                    if (*pos - *target).abs() < REST && vel.abs() < REST { (*target, true) } else { (*pos, false) }
                }
            };
            store.set(*s, value);
            !done
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_ends_and_shape() {
        for e in [Easing::Linear, Easing::EaseIn, Easing::EaseOut, Easing::EaseInOut] {
            assert!(e.apply(0.0).abs() < 1e-9 && (e.apply(1.0) - 1.0).abs() < 1e-9);
        }
        assert!((Easing::EaseInOut.apply(0.5) - 0.5).abs() < 1e-6);
        assert!(Easing::EaseIn.apply(0.25) < 0.25 && Easing::EaseOut.apply(0.25) > 0.25);
    }

    #[test]
    fn tween_hits_values_at_times() {
        let mut st = Store::new();
        let s = st.signal(0.0);
        let mut an = Animator::new();
        an.tween(&st, s, 100.0, 1000.0, Easing::Linear, 0.0);
        an.tick(&mut st, 250.0);
        assert_eq!(*st.get(s), 25.0);
        an.tick(&mut st, 1000.0);
        assert_eq!(*st.get(s), 100.0);
        assert!(!an.is_active());
    }

    #[test]
    fn spring_is_frame_rate_independent_and_settles() {
        let run = |frame_ms: f64| {
            let mut st = Store::new();
            let s = st.signal(0.0);
            let mut an = Animator::new();
            an.spring_to(&st, s, 1.0, Spring::BOUNCY, 0.0);
            let mut t = 0.0;
            while t < 300.0 {
                t = (t + frame_ms).min(300.0);
                an.tick(&mut st, t);
            }
            *st.get(s)
        };
        assert_eq!(run(16.0), run(7.0));
        let mut st = Store::new();
        let s = st.signal(0.0);
        let mut an = Animator::new();
        an.spring_to(&st, s, 1.0, Spring::SNAPPY, 0.0);
        let mut peak: f64 = 0.0;
        for i in 1..=3000 {
            an.tick(&mut st, i as f64);
            peak = peak.max(*st.get(s));
        }
        assert!(peak > 1.0, "snappy overshoots a little");
        assert_eq!(*st.get(s), 1.0);
        assert!(!an.is_active());
    }
}
