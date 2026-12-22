//! Deterministic animation: a clock that only moves when told, easing curves,
//! tweens, springs, keyframes, sequences and staggers that drive `f64` signals.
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

    /// The spring kept inside what the 1 ms integration step handles:
    /// mass > 0, stiffness/mass in 1..=1e6, damping/mass up to 1000 (larger
    /// values diverge to NaN) and at least 5 % of critical (or it never rests).
    pub fn sane(self) -> Self {
        let ok = |v: f64, d: f64| if v.is_finite() { v } else { d };
        let mass = ok(self.mass, 1.0).max(1e-3);
        let stiffness = ok(self.stiffness, Self::SNAPPY.stiffness).clamp(mass, 1e6 * mass);
        // at least 5 % of critical damping, so that it comes to rest
        let least = 0.1 * (stiffness * mass).sqrt();
        let damping = ok(self.damping, Self::SNAPPY.damping).clamp(least, (1e3 * mass).max(least));
        Self { stiffness, damping, mass }
    }

    /// One semi-implicit Euler step of `dt` seconds.
    fn step(&self, pos: &mut f64, vel: &mut f64, target: f64, dt: f64) {
        let force = -self.stiffness * (*pos - target) - self.damping * *vel;
        *vel += force / self.mass * dt;
        *pos += *vel * dt;
    }
}

#[derive(Clone, Debug)]
enum Motion {
    Tween {
        from: f64,
        to: f64,
        start: f64,
        duration: f64,
        easing: Easing,
    },
    Spring {
        spring: Spring,
        pos: f64,
        vel: f64,
        target: f64,
        at_ms: f64,
    },
    /// Segments `(end time, end value, easing)` from `(start, from)`, times absolute.
    Keys {
        from: f64,
        start: f64,
        keys: Vec<(f64, f64, Easing)>,
    },
}

/// One step of a sequence: go to `to` in `duration` ms with `easing`
/// (a hold is a step to the same value).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub to: f64,
    pub duration: f64,
    pub easing: Easing,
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

    /// Like [`Animator::tween`], starting `delay_ms` after `now` (the value
    /// holds until then).
    #[allow(clippy::too_many_arguments)]
    pub fn tween_after(
        &mut self,
        store: &Store,
        s: Signal<f64>,
        to: f64,
        delay_ms: f64,
        duration_ms: f64,
        easing: Easing,
        now: f64,
    ) {
        let from = *store.get(s);
        let step = Step { to, duration: duration_ms, easing };
        self.replace(s, Motion::Keys { from, start: now, keys: keys(from, delay_ms.max(0.0), now, &[step]) });
    }

    /// Keyframes: `(time after now in ms, value)`, sorted by time; each
    /// segment eases with `easing`. A key at 0 jumps there first.
    pub fn keyframes(&mut self, store: &Store, s: Signal<f64>, frames: &[(f64, f64)], easing: Easing, now: f64) {
        let mut from = *store.get(s);
        let mut start = 0.0;
        let mut steps = vec![];
        for &(at, v) in frames {
            if at <= 0.0 && steps.is_empty() {
                from = v;
                continue;
            }
            steps.push(Step { to: v, duration: (at - start).max(0.0), easing });
            start = at.max(start);
        }
        self.replace(s, Motion::Keys { from, start: now, keys: keys(from, 0.0, now, &steps) });
    }

    /// Runs `steps` one after the other from the current value.
    pub fn sequence(&mut self, store: &Store, s: Signal<f64>, steps: &[Step], now: f64) {
        let from = *store.get(s);
        self.replace(s, Motion::Keys { from, start: now, keys: keys(from, 0.0, now, steps) });
    }

    /// The same tween on each signal, the i-th starting `i * step_ms` later.
    #[allow(clippy::too_many_arguments)]
    pub fn stagger(
        &mut self,
        store: &Store,
        signals: &[Signal<f64>],
        to: f64,
        step_ms: f64,
        duration_ms: f64,
        easing: Easing,
        now: f64,
    ) {
        for (i, s) in signals.iter().enumerate() {
            self.tween_after(store, *s, to, i as f64 * step_ms, duration_ms, easing, now);
        }
    }

    /// Moves `s` toward `target` with a spring; a spring already running on
    /// `s` keeps its velocity (retargeting is smooth).
    pub fn spring_to(&mut self, store: &Store, s: Signal<f64>, target: f64, spring: Spring, now: f64) {
        let spring = spring.sane();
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

    /// Stops any motion on `s`; the value stays where it is.
    pub fn stop(&mut self, s: Signal<f64>) {
        self.tracks.retain(|(t, _)| t.id() != s.id());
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
                Motion::Keys { from, start, keys } => {
                    let (mut a, mut t0) = (*from, *start);
                    let mut out = None;
                    for &(t1, b, e) in keys.iter() {
                        if now < t1 {
                            let x = if t1 > t0 { ((now - t0) / (t1 - t0)).max(0.0) } else { 1.0 };
                            out = Some(a + (b - a) * e.apply(x));
                            break;
                        }
                        (a, t0) = (b, t1);
                    }
                    match out {
                        Some(v) => (v, false),
                        None => (a, true),
                    }
                }
                Motion::Spring { spring, pos, vel, target, at_ms } => {
                    // a long gap between frames: the spring has long settled
                    if now - *at_ms > 10_000.0 {
                        *pos = *target;
                        *vel = 0.0;
                        *at_ms = now;
                    }
                    // counted, not `while at + STEP <= now`: at a clock past 2^53 ms
                    // adding a step no longer changes the time and that loop never ends
                    let steps = ((now - *at_ms) / STEP_MS).floor();
                    if steps >= 1.0 {
                        // at most the 10 s window above (a NaN clock gives 0 steps)
                        for _ in 0..(steps.min(10_000.0 / STEP_MS + 1.0) as usize) {
                            spring.step(pos, vel, *target, STEP_MS / 1000.0);
                        }
                        *at_ms += steps * STEP_MS;
                    }
                    let settled = (*pos - *target).abs() < REST && vel.abs() < REST;
                    if settled || !pos.is_finite() || !vel.is_finite() { (*target, true) } else { (*pos, false) }
                }
            };
            store.set(*s, value);
            !done
        });
    }
}

/// Absolute segments for `steps` after a hold of `delay` (from `from`).
fn keys(from: f64, delay: f64, now: f64, steps: &[Step]) -> Vec<(f64, f64, Easing)> {
    let mut t = now;
    let mut out = vec![];
    if delay > 0.0 {
        t += delay;
        out.push((t, from, Easing::Linear));
    }
    for st in steps {
        t += st.duration.max(0.0);
        out.push((t, st.to, st.easing));
    }
    out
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

    #[test]
    fn spring_at_a_huge_or_bad_clock_ends() {
        // past 2^53 ms adding one step does not change the time (an endless loop before)
        for now in [1e17, 1e300, f64::INFINITY, f64::NAN] {
            let mut st = Store::new();
            let s = st.signal(0.0);
            let mut an = Animator::new();
            an.spring_to(&st, s, 1.0, Spring::SNAPPY, now);
            an.tick(&mut st, now + 5.0);
            an.tick(&mut st, now + 20_000.0);
        }
        let mut st = Store::new();
        let s = st.signal(0.0);
        let mut an = Animator::new();
        an.spring_to(&st, s, 1.0, Spring::SNAPPY, 0.0);
        an.tick(&mut st, 1e17);
        assert_eq!(*st.get(s), 1.0, "a long gap settles the spring");
    }

    #[test]
    fn keyframes_sequence_and_stagger_hit_values_at_times() {
        let mut st = Store::new();
        let (a, b, c) = (st.signal(0.0f64), st.signal(0.0f64), st.signal(0.0f64));
        let mut an = Animator::new();
        an.keyframes(&st, a, &[(0.0, 10.0), (100.0, 20.0), (300.0, 0.0)], Easing::Linear, 0.0);
        an.sequence(
            &st,
            b,
            &[
                Step { to: 5.0, duration: 50.0, easing: Easing::Linear },
                Step { to: 5.0, duration: 50.0, easing: Easing::Linear },
            ],
            0.0,
        );
        an.stagger(&st, &[c], 1.0, 0.0, 100.0, Easing::Linear, 0.0);
        let mut at = |t: f64, st: &mut Store| {
            an.tick(st, t);
            (*st.get(a), *st.get(b), *st.get(c))
        };
        assert_eq!(at(0.0, &mut st), (10.0, 0.0, 0.0));
        assert_eq!(at(50.0, &mut st), (15.0, 5.0, 0.5));
        assert_eq!(at(75.0, &mut st), (17.5, 5.0, 0.75));
        assert_eq!(at(200.0, &mut st), (10.0, 5.0, 1.0));
        assert_eq!(at(400.0, &mut st), (0.0, 5.0, 1.0));
        assert!(!an.is_active());
        // A delayed tween holds, then moves.
        let d = st.signal(2.0f64);
        an.tween_after(&st, d, 4.0, 100.0, 100.0, Easing::Linear, 400.0);
        an.tick(&mut st, 450.0);
        assert_eq!(*st.get(d), 2.0);
        an.tick(&mut st, 550.0);
        assert_eq!(*st.get(d), 3.0);
    }

    #[test]
    fn extreme_springs_settle_without_nan() {
        for spring in [
            Spring { stiffness: 1e9, damping: 22.0, mass: 1.0 },
            Spring { stiffness: 300.0, damping: 1e9, mass: 1.0 },
            Spring { stiffness: f64::NAN, damping: -5.0, mass: 0.0 },
        ] {
            let mut st = Store::new();
            let s = st.signal(0.0);
            let mut an = Animator::new();
            an.spring_to(&st, s, 1.0, spring, 0.0);
            let mut t = 0.0;
            while t < 60_000.0 && an.is_active() {
                t += 16.0;
                an.tick(&mut st, t);
            }
            assert!(!an.is_active(), "{spring:?} still moving");
            assert_eq!(*st.get(s), 1.0, "{spring:?}");
        }
        // a long pause between frames ends the spring at once
        let mut st = Store::new();
        let s = st.signal(0.0);
        let mut an = Animator::new();
        an.spring_to(&st, s, 1.0, Spring::BOUNCY, 0.0);
        an.tick(&mut st, 1e12);
        assert_eq!(*st.get(s), 1.0);
    }
}
