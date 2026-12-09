//! The ten reference animations in Slint (bench/animations/README.md).
//!   slint-anims --screen NAME
//! `step` + 1 every 1500 ms. With ANIM_SECONDS set, prints one JSON line with
//! every frame (ms since start, render ms) after that many seconds and exits.
//! Frame times come from the rendering notifier (femtovg renderer).
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

const SCREENS: [&str; 10] = ["Gauge", "List", "Page", "Card", "Spring", "Cascade", "Ring", "Toast", "Chart", "Theme"];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = args.iter().position(|a| a == "--screen").and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
    let Some(index) = SCREENS.iter().position(|s| *s == name) else {
        eprintln!("usage: slint-anims --screen {}", SCREENS.join("|"));
        std::process::exit(2);
    };
    let seconds: Option<f64> = std::env::var("ANIM_SECONDS").ok().and_then(|v| v.parse().ok());
    let ui = Anims::new().unwrap();
    ui.set_screen(index as i32);
    let start = Instant::now();
    let timer = slint::Timer::default();
    let weak = ui.as_weak();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(1500), move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_step(ui.get_step() + 1);
        }
    });
    let began = Rc::new(Cell::new(Instant::now()));
    let frames = Rc::new(RefCell::new(Vec::<(f64, f64)>::new()));
    let notifier = ui.window().set_rendering_notifier({
        let (began, frames) = (began.clone(), frames.clone());
        move |state, _| match state {
            slint::RenderingState::BeforeRendering => began.set(Instant::now()),
            slint::RenderingState::AfterRendering => {
                let t = start.elapsed().as_secs_f64() * 1e3;
                frames.borrow_mut().push((t, began.get().elapsed().as_secs_f64() * 1e3));
            }
            _ => {}
        }
    });
    // a timer, not the next frame: a still screen draws no frames
    let _done = seconds.map(|s| {
        let frames = frames.clone();
        let done = slint::Timer::default();
        done.start(slint::TimerMode::SingleShot, Duration::from_secs_f64(s), move || {
            let list: Vec<String> = frames.borrow().iter().map(|(t, r)| format!("[{t:.3},{r:.3}]")).collect();
            println!("{{\"mode\":\"anim\",\"toolkit\":\"slint\",\"screen\":\"{name}\",\"frames\":[{}]}}", list.join(","));
            let _ = slint::quit_event_loop();
        });
        done
    });
    if notifier.is_err() {
        eprintln!("slint-anims: this renderer has no rendering notifier; use SLINT_BACKEND=winit-femtovg");
        std::process::exit(1);
    }
    ui.run().unwrap();
}
