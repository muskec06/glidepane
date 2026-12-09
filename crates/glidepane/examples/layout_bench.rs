//! Layout time of the reference dashboard's tree (the structure of
//! examples/ui/dashboard.gp) with Inter measured by parley:
//!   layout_bench [N]   N frames; prints one JSON line
//! `first`: a new tree laid out from nothing (all text measured).
//! `frame`: per frame the gauge number and the three tile values change
//! (simulation of bench/), then only changed text and its ancestors are laid out again.

use glidepane::demo::Sim;
use glidepane::layout::{Al, Dim, Kind, Layout, Style, TextStyle};
use glidepane::render::Fonts;
use std::time::Instant;

fn t(s: &str, size: f32, weight: f32) -> Kind {
    Kind::Text(TextStyle { text: s.into(), size, weight, ..Default::default() })
}

struct Dash {
    l: Layout,
    root: usize,
    number: usize,
    values: [usize; 3],
}

fn build() -> Dash {
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    // status bar
    let st = Style { padding: [0.0, 20.0, 0.0, 20.0], gap: 10.0, align: (Al::Start, Al::Center), ..Style::default() };
    let row = l.add(Some(root), Kind::Row, st.size(Dim::Fill, Dim::Px(48.0)));
    l.add(Some(row), t("Line 3 · Spindle A", 16.0, 600.0), Style::default());
    l.add(Some(row), Kind::Box, Style { grow: 1.0, ..Style::default() });
    let pill = l.add(Some(row), Kind::Box, Style::px(96.0, 26.0));
    let ps = Style { padding: [0.0, 10.0, 0.0, 10.0], gap: 7.0, align: (Al::Start, Al::Center), ..Style::default() };
    let prow = l.add(Some(pill), Kind::Row, ps.size(Dim::Fill, Dim::Fill));
    l.add(Some(prow), Kind::Box, Style::px(8.0, 8.0));
    l.add(Some(prow), t("Running", 12.0, 600.0), Style::default());
    l.add(Some(row), t("14:32", 14.0, 400.0), Style::default());
    l.add(Some(root), Kind::Box, Style::at(0.0, 47.0).size(Dim::Fill, Dim::Px(1.0)));
    // gauge
    let g = l.add(Some(root), Kind::Box, Style::at(20.0, 64.0).size(Dim::Px(290.0), Dim::Px(316.0)));
    let dial = l.add(Some(g), Kind::Box, Style::at(30.0, 22.0).size(Dim::Px(230.0), Dim::Px(230.0)));
    for _ in 0..3 {
        l.add(Some(dial), Kind::Box, Style::default());
    }
    let number = l.add(Some(dial), t("1260", 44.0, 700.0), Style::at(0.0, 82.0).size(Dim::Fill, Dim::Auto));
    l.add(Some(dial), t("RPM", 13.0, 500.0), Style::at(0.0, 136.0).size(Dim::Fill, Dim::Auto));
    l.add(Some(g), t("Spindle speed · limit 3000", 13.0, 400.0), Style::at(0.0, 282.0).size(Dim::Fill, Dim::Auto));
    // tiles
    let mut values = [0; 3];
    for (k, (x, w, label, unit)) in
        [(326.0, 146.0, "Temperature", "°C"), (484.0, 146.0, "Pressure", "bar"), (642.0, 138.0, "Output", "pcs")]
            .into_iter()
            .enumerate()
    {
        let tile = l.add(Some(root), Kind::Box, Style::at(x, 64.0).size(Dim::Px(w), Dim::Px(84.0)));
        let cs = Style { padding: [14.0; 4], gap: 4.0, ..Style::default() };
        let col = l.add(Some(tile), Kind::Column, cs.size(Dim::Fill, Dim::Fill));
        l.add(Some(col), t(label, 12.0, 500.0), Style::default());
        let vr = l.add(Some(col), Kind::Row, Style { gap: 5.0, align: (Al::Start, Al::End), ..Style::default() });
        values[k] = l.add(Some(vr), t("0", 26.0, 600.0), Style::default());
        l.add(Some(vr), t(unit, 13.0, 400.0), Style::default());
    }
    // chart
    let c = l.add(Some(root), Kind::Box, Style::at(326.0, 160.0).size(Dim::Px(454.0), Dim::Px(220.0)));
    l.add(Some(c), t("Vibration, last 60 s", 12.0, 500.0), Style::at(16.0, 12.0));
    l.add(Some(c), t("mm/s", 12.0, 400.0), Style::at(16.0, 12.0).size(Dim::Px(422.0), Dim::Auto));
    for i in 0..3 {
        l.add(Some(c), Kind::Box, Style::at(16.0, 62.0 + i as f32 * 48.0).size(Dim::Px(422.0), Dim::Px(1.0)));
    }
    let plot = l.add(Some(c), Kind::Box, Style::at(16.0, 40.0).size(Dim::Px(422.0), Dim::Px(164.0)));
    l.add(Some(plot), Kind::Box, Style::default());
    l.add(Some(plot), Kind::Box, Style::default());
    // buttons
    let br =
        l.add(Some(root), Kind::Row, Style { gap: 12.0, ..Style::at(20.0, 396.0) }.size(Dim::Px(760.0), Dim::Px(64.0)));
    for label in ["Pause", "Recipe", "Alarms", "Stop"] {
        let b = l.add(Some(br), Kind::Box, Style { grow: 1.0, ..Style::default() });
        l.add(Some(b), t(label, 15.0, 600.0), Style::default().size(Dim::Fill, Dim::Fill));
    }
    Dash { l, root, number, values }
}

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("{{\"median_ms\":{:.4},\"p99_ms\":{:.4},\"max_ms\":{:.4}}}", p(0.5), p(0.99), v[v.len() - 1])
}

fn main() {
    let frames: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(600);
    let mut fonts = Fonts::inter().expect("fonts");
    let mut first = vec![];
    for _ in 0..50 {
        let mut d = build();
        let t0 = Instant::now();
        d.l.compute(d.root, 800.0, 480.0, &mut glidepane::measure_with(&mut fonts));
        first.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    let mut d = build();
    d.l.compute(d.root, 800.0, 480.0, &mut glidepane::measure_with(&mut fonts));
    let mut sim = Sim::default();
    let mut times = Vec::with_capacity(frames);
    for f in 0..frames {
        if f % 2 == 0 {
            sim.step();
        }
        let tt = sim.tick as f32 * 0.033;
        let t0 = Instant::now();
        d.l.set_text(d.number, &format!("{}", (sim.rpm() * 3000.0).round()));
        d.l.set_text(d.values[0], &format!("{:.1}", 68.0 + 1.5 * (tt * 0.4).sin()));
        d.l.set_text(d.values[1], &format!("{:.1}", 4.2 + 0.2 * (tt * 0.9).sin()));
        d.l.set_text(d.values[2], &format!("1 {}", 284 + sim.tick / 30));
        d.l.compute(d.root, 800.0, 480.0, &mut glidepane::measure_with(&mut fonts));
        times.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    println!(
        "{{\"mode\":\"layout\",\"nodes\":{},\"first\":{},\"frames\":{frames},\"frame\":{},\"note\":\"frame: 4 texts set, changed ones re-measured (parley), taffy relayout\"}}",
        d.l.len(),
        stats(&mut first),
        stats(&mut times)
    );
}
