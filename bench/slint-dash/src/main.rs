//! Kadran spike: the reference dashboard in Slint.
//!   slint-dash                      window; prints first-frame and frame times
//!   slint-dash --png out.png        headless software render of one frame
//!   slint-dash --bench N            headless software render, N animated frames
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

/// The simulated machine: same formulas as the Flutter version.
struct Sim {
    tick: u64,
    samples: Vec<f32>,
}

impl Sim {
    fn new() -> Self {
        let mut sim = Sim { tick: 0, samples: Vec::new() };
        for _ in 0..120 {
            sim.step();
        }
        sim
    }
    fn step(&mut self) {
        self.tick += 1;
        let t = self.tick as f32 * 0.033;
        let v = 0.5 + 0.28 * (t * 1.7).sin() + 0.14 * (t * 4.3).sin() + 0.06 * (t * 11.0).sin();
        self.samples.push(v.clamp(0.02, 0.98));
        if self.samples.len() > 120 {
            self.samples.remove(0);
        }
    }
    fn rpm(&self) -> f32 {
        // a new target every 36 ticks (~1.2 s)
        let k = (self.tick / 36) as f32;
        0.5 + 0.42 * (k * 2.1).sin()
    }
    fn paths(&self) -> (String, String) {
        let (w, h) = (422.0f32, 164.0f32);
        let mut line = String::new();
        for (i, v) in self.samples.iter().enumerate() {
            let x = i as f32 * w / 119.0;
            let y = h - v * h;
            line.push_str(&format!("{}{:.1} {:.1} ", if i == 0 { "M" } else { "L" }, x, y));
        }
        let area = format!("{line}L{w:.1} {h:.1} L0 {h:.1} Z");
        (line, area)
    }
}

fn apply(ui: &Dashboard, sim: &Sim) {
    let (line, area) = sim.paths();
    ui.set_chart_line(line.into());
    ui.set_chart_area(area.into());
    ui.set_rpm(sim.rpm());
    let t = sim.tick as f32 * 0.033;
    ui.set_temperature(format!("{:.1}", 68.0 + 1.5 * (t * 0.4).sin()).into());
    ui.set_pressure(format!("{:.1}", 4.2 + 0.2 * (t * 0.9).sin()).into());
    ui.set_output(format!("1 {}", 284 + sim.tick / 30).into());
}

// ---- headless platform (software renderer, mock clock) -------------------
struct Headless {
    window: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    now: Rc<Cell<Duration>>,
}

impl slint::platform::Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.now.get()
    }
}

fn headless(frames: usize, png: Option<String>) {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
    let (w, h) = (800usize, 480usize);
    // REPAINT=full: every frame draws the whole screen; dirty (default): only what changed.
    let full = std::env::var("REPAINT").as_deref() == Ok("full");
    let rgb565_out = std::env::var("PIXEL").as_deref() == Ok("565");
    let window = MinimalSoftwareWindow::new(if full { RepaintBufferType::NewBuffer } else { RepaintBufferType::ReusedBuffer });
    let now = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless { window: window.clone(), now: now.clone() })).unwrap();
    let ui = Dashboard::new().unwrap();
    window.set_size(slint::PhysicalSize::new(w as u32, h as u32));
    ui.show().unwrap();
    let mut sim = Sim::new();
    apply(&ui, &sim);
    let mut rgb = vec![slint::Rgb8Pixel::default(); w * h];
    let mut rgb565 = vec![Rgb565Pixel::default(); w * h];
    let mut times = Vec::with_capacity(frames);
    let mut dirty_px = 0u64;
    for frame in 0..frames.max(1) {
        now.set(Duration::from_millis(frame as u64 * 16));
        if frame % 2 == 0 {
            sim.step();
            apply(&ui, &sim);
        }
        slint::platform::update_timers_and_animations();
        if full {
            window.request_redraw();
        }
        let start = Instant::now();
        window.draw_if_needed(|renderer| {
            let region = if rgb565_out { renderer.render(&mut rgb565, w) } else { renderer.render(&mut rgb, w) };
            let size = region.bounding_box_size();
            dirty_px += size.width as u64 * size.height as u64;
        });
        if frame > 0 {
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }
    if let Some(path) = png {
        let file = std::fs::File::create(&path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let bytes: Vec<u8> = rgb.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        enc.write_header().unwrap().write_image_data(&bytes).unwrap();
    }
    if frames > 1 {
        println!(
            "{{\"mode\":\"headless-software\",\"repaint\":\"{}\",\"pixel\":\"{}\",\"frames\":{},\"avg_dirty_share\":{:.2},\"render\":{}}}",
            if full { "full" } else { "dirty" },
            if rgb565_out { "rgb565" } else { "rgb888" },
            frames,
            dirty_px as f64 / (frames as f64 * (w * h) as f64),
            stats(&mut times)
        );
    }
}

fn stats(v: &mut [f64]) -> String {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pick = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("{{\"median_ms\":{:.3},\"p99_ms\":{:.3},\"max_ms\":{:.3}}}", pick(0.5), pick(0.99), pick(1.0))
}

fn since_launch_ms() -> Option<f64> {
    let launch: u128 = std::env::var("LAUNCH_EPOCH_US").ok()?.parse().ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_micros();
    Some((now - launch) as f64 / 1000.0)
}

fn windowed() {
    let ui = Dashboard::new().unwrap();
    let sim = Rc::new(RefCell::new(Sim::new()));
    apply(&ui, &sim.borrow());
    let weak = ui.as_weak();
    ui.on_action(move |name| {
        println!("{{\"action\":\"{name}\"}}");
        if name == "toggle" {
            if let Some(ui) = weak.upgrade() {
                ui.set_running(!ui.get_running());
            }
        }
    });
    let timer = slint::Timer::default();
    let weak = ui.as_weak();
    let sim2 = sim.clone();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(33), move || {
        if let Some(ui) = weak.upgrade() {
            sim2.borrow_mut().step();
            apply(&ui, &sim2.borrow());
        }
    });
    // Frame timing where the renderer supports a notifier (femtovg/skia).
    let frames: usize = std::env::var("BENCH_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let started = Rc::new(Cell::new(Instant::now()));
    let times = Rc::new(RefCell::new(Vec::<f64>::new()));
    let first = Rc::new(Cell::new(true));
    let notifier = ui.window().set_rendering_notifier({
        let (started, times, first) = (started.clone(), times.clone(), first.clone());
        move |state, _| match state {
            slint::RenderingState::BeforeRendering => started.set(Instant::now()),
            slint::RenderingState::AfterRendering => {
                if first.replace(false) {
                    if let Some(ms) = since_launch_ms() {
                        println!("{{\"first_frame_ms\":{ms:.1}}}");
                    }
                }
                let mut t = times.borrow_mut();
                t.push(started.get().elapsed().as_secs_f64() * 1000.0);
                if frames > 0 && t.len() == frames + 30 {
                    let mut v = t[30..].to_vec();
                    println!("{{\"mode\":\"window\",\"frames\":{},\"render\":{}}}", frames, stats(&mut v));
                    let _ = slint::quit_event_loop();
                }
            }
            _ => {}
        }
    });
    if notifier.is_err() {
        // software renderer in a window: no notifier; report first frame from a timer
        let first = first.clone();
        slint::Timer::single_shot(Duration::from_millis(0), move || {
            if first.replace(false) {
                if let Some(ms) = since_launch_ms() {
                    println!("{{\"first_frame_ms\":{ms:.1},\"note\":\"event loop start, not frame\"}}");
                }
            }
        });
    }
    ui.run().unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--png") => headless(1, Some(args[2].clone())),
        Some("--bench") => headless(args[2].parse().unwrap(), args.get(3).cloned()),
        _ => windowed(),
    }
}
