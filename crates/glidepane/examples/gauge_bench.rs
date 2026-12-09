//! phase-0/04 measurement: the dashboard with a moving gauge (new target
//! every 1.2 s, 1 s ease-in-out tween, like bench/slint-dash), 600 frames at
//! 60 Hz on the deterministic clock. Prints JSON: frame time with dirty
//! regions and with full redraws, and the dirty share of the screen.
//! `cargo run --release -p glidepane --example gauge_bench [-- --threads N]`

use glidepane::core::anim::{Animator, Easing};
use glidepane::core::reactive::Store;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use std::time::Instant;

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn run(dirty: bool, threads: u16) -> (Vec<f64>, f64, f64) {
    let mut st = Store::new();
    let (mut scene, value) = glidepane::demo::dashboard(&mut st);
    let mut r = CpuRenderer::new(Fonts::inter().expect("fonts"), threads);
    let mut pm = Pixmap::new(scene.width, scene.height);
    scene.update(&st);
    let first = scene.take_damage(4);
    r.render(&scene, &mut pm, &first);
    let mut an = Animator::new();
    let (mut times, mut share, mut regions) = (Vec::new(), 0.0, 0.0);
    let frames = 600;
    for f in 1..=frames {
        let now = f as f64 * 1000.0 / 60.0;
        let k = (now / 1200.0).floor();
        if f == 1 || (now / 1200.0).floor() != ((now - 1000.0 / 60.0) / 1200.0).floor() {
            an.tween(&st, value, 0.5 + 0.42 * (k * 2.1).sin(), 1000.0, Easing::EaseInOut, now);
        }
        let t0 = Instant::now();
        an.tick(&mut st, now);
        scene.update(&st);
        let damage = scene.take_damage(4);
        if dirty {
            r.render(&scene, &mut pm, &damage);
        } else {
            r.render(&scene, &mut pm, &[scene.full_rect()]);
        }
        times.push(t0.elapsed().as_secs_f64() * 1e3);
        if std::env::var_os("GAUGE_TRACE").is_some() && dirty {
            eprintln!("{f} {:.3} {:?}", times[times.len() - 1], damage);
        }
        share += damage.iter().map(|d| d.area()).sum::<u64>() as f64 / (800.0 * 480.0);
        regions += damage.len() as f64;
    }
    (times, share / frames as f64, regions / frames as f64)
}

fn main() {
    let threads: u16 =
        std::env::args().skip_while(|a| a != "--threads").nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
    let (mut dirty, share, regions) = run(true, threads);
    let (mut full, _, _) = run(false, threads);
    println!(
        "{{\"scene\":\"dashboard 800x480, moving gauge\",\"frames\":600,\"threads\":{threads},\"avg_dirty_share\":{share:.3},\"avg_regions\":{regions:.2},\"frame_dirty\":{},\"frame_full\":{}}}",
        stats(&mut dirty),
        stats(&mut full)
    );
}
