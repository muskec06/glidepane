//! phase-1/03: each layout container and wrapped / cut text, with real
//! fonts: positions checked by number, pixels by snapshot.

use glidepane::core::Color;
use glidepane::core::kurbo::{Point, RoundedRect};
use glidepane::core::scene::{Align, NodeKind, Scene};
use glidepane::demo::{ACCENT, BG, LINE, PANEL, TEXT, WARN};
use glidepane::layout::{Al, Dim, Frame, Kind, Layout, Style, TextStyle};
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn fonts() -> Fonts {
    Fonts::inter().expect("fonts")
}

fn text(s: &str, size: f32, weight: f32) -> Kind {
    Kind::Text(TextStyle { text: s.into(), size, weight, ..Default::default() })
}

/// Draws every node: boxes as outlined panels (colour by depth), text in TEXT.
fn draw(name: &str, l: &Layout, w: u32, h: u32, fonts: &mut Fonts) {
    let mut s = Scene::new(w, h, BG);
    let root = Scene::ROOT;
    let tones = [PANEL, LINE, Color::hex(0x1d3a33), Color::hex(0x3a2a12)];
    for i in 1..l.len() {
        let f = l.frame(i);
        let kind = match l.kind(i) {
            Kind::Text(t) => {
                let shown = match t.lines {
                    Some(n) => fonts.fit(&t.text, f.w, t.size, t.weight, n),
                    None => t.text.clone(),
                };
                NodeKind::Text {
                    text: shown,
                    origin: Point::new(f.x as f64, f.y as f64),
                    width: f.w as f64 + 0.5,
                    size: t.size,
                    weight: t.weight,
                    color: TEXT,
                    align: Align::Start,
                    lines: t.lines.unwrap_or(1),
                }
            }
            k => NodeKind::Rect {
                rect: RoundedRect::new(f.x as f64, f.y as f64, (f.x + f.w) as f64, (f.y + f.h) as f64, 4.0),
                fill: Some(tones[i % tones.len()].into()),
                border: Some((1.0, if matches!(k, Kind::Box) { ACCENT } else { WARN })),
            },
        };
        s.add(root, kind);
    }
    let mut pm = Pixmap::new(w, h);
    CpuRenderer::new(fonts_for_render(), 0).render(&s, &mut pm, &[s.full_rect()]);
    assert_snapshot(name, &pm, ARCH);
}

fn fonts_for_render() -> Fonts {
    fonts()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.5
}

#[test]
fn layout_row() {
    let mut fonts = fonts();
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    let st = Style { padding: [0.0, 20.0, 0.0, 20.0], gap: 10.0, align: (Al::Start, Al::Center), ..Style::default() };
    let row = l.add(Some(root), Kind::Row, st.size(Dim::Fill, Dim::Px(48.0)));
    let title = l.add(Some(row), text("Line 3 · Spindle A", 16.0, 600.0), Style::default());
    l.add(Some(row), Kind::Box, Style { grow: 1.0, ..Style::default() });
    let pill = l.add(Some(row), Kind::Box, Style::px(96.0, 26.0));
    let clock = l.add(Some(row), text("14:32", 14.0, 400.0), Style::default());
    l.compute(root, 400.0, 64.0, &mut glidepane::measure_with(&mut fonts));
    let (t, p, c) = (l.frame(title), l.frame(pill), l.frame(clock));
    assert_eq!((t.x, p.w, p.h), (20.0, 96.0, 26.0));
    assert!(near(c.x + c.w, 380.0), "clock ends at the right padding: {c:?}");
    assert!(near(p.x + p.w + 10.0, c.x), "gap before the clock: {p:?} {c:?}");
    assert!(near(p.y + p.h / 2.0, 24.0) && near(t.y + t.h / 2.0, 24.0), "centred: {p:?} {t:?}");
    assert!(t.w > 100.0 && t.w < 180.0, "measured title {t:?}");
    draw("layout_row", &l, 400, 64, &mut fonts);
}

#[test]
fn layout_column() {
    let mut fonts = fonts();
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    let tile = l.add(Some(root), Kind::Box, Style::at(10.0, 10.0).size(Dim::Px(146.0), Dim::Px(84.0)));
    let cs = Style { padding: [14.0; 4], gap: 4.0, ..Style::default() };
    let col = l.add(Some(tile), Kind::Column, cs.size(Dim::Fill, Dim::Fill));
    let label = l.add(Some(col), text("Temperature", 12.0, 500.0), Style::default());
    let row = l.add(Some(col), Kind::Row, Style { gap: 5.0, align: (Al::Start, Al::End), ..Style::default() });
    let value = l.add(Some(row), text("68.4", 26.0, 600.0), Style::default());
    let unit = l.add(Some(row), text("°C", 13.0, 400.0), Style::default());
    let mut m = glidepane::measure_with(&mut fonts);
    l.compute(root, 166.0, 104.0, &mut m);
    let (lb, v, u) = (l.frame(label), l.frame(value), l.frame(unit));
    assert_eq!((lb.x, lb.y), (24.0, 24.0));
    assert!(near(v.y, lb.y + lb.h + 4.0), "{lb:?} {v:?}");
    assert!(near(u.x, v.x + v.w + 5.0) && near(u.y + u.h, v.y + v.h), "unit after value, bottom-aligned: {v:?} {u:?}");
    // a longer value pushes the unit right
    l.set_text(value, "1 284.5");
    l.compute(root, 166.0, 104.0, &mut m);
    drop(m);
    assert!(near(l.frame(unit).x, l.frame(value).x + l.frame(value).w + 5.0) && l.frame(unit).x > u.x);
    draw("layout_column", &l, 166, 104, &mut fonts);
}

#[test]
fn layout_grid() {
    let mut fonts = fonts();
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    let gs = Style { gap: 8.0, padding: [8.0; 4], ..Style::at(10.0, 10.0) }.size(Dim::Px(300.0), Dim::Auto);
    let g = l.add(Some(root), Kind::Grid { columns: 3 }, gs);
    let cells: Vec<usize> = [None, Some((1, 0, 2, 1)), None, None, Some((1, 1, 1, 2)), None]
        .iter()
        .map(|c| l.add(Some(g), Kind::Box, Style { cell: *c, ..Style::default() }.size(Dim::Auto, Dim::Px(30.0))))
        .collect();
    l.compute(root, 320.0, 160.0, &mut glidepane::measure_with(&mut fonts));
    let col = (300.0 - 16.0 - 16.0) / 3.0;
    let f0 = l.frame(cells[0]);
    assert!(near(f0.w, col) && f0.x == 18.0 && f0.y == 18.0, "{f0:?}");
    assert!(near(l.frame(cells[1]).w, 2.0 * col + 8.0), "span 2");
    assert!(near(l.frame(cells[2]).y, 18.0 + 30.0 + 8.0), "next row");
    draw("layout_grid", &l, 320, 160, &mut fonts);
}

#[test]
fn layout_box() {
    let mut fonts = fonts();
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    let a = l.add(Some(root), Kind::Box, Style::at(10.0, 10.0).size(Dim::Px(120.0), Dim::Px(60.0)));
    let rest = l.add(Some(root), Kind::Box, Style::at(140.0, 10.0));
    let inner = l.add(Some(rest), Kind::Box, Style::at(10.0, 10.0).size(Dim::Fill, Dim::Px(20.0)));
    let t = l.add(Some(a), text("at 10, 10", 13.0, 500.0), Style::at(8.0, 8.0));
    l.compute(root, 300.0, 100.0, &mut glidepane::measure_with(&mut fonts));
    assert_eq!(l.frame(rest), Frame { x: 140.0, y: 10.0, w: 160.0, h: 90.0 });
    assert_eq!(l.frame(inner), Frame { x: 150.0, y: 20.0, w: 150.0, h: 20.0 });
    assert_eq!((l.frame(t).x, l.frame(t).y), (18.0, 18.0));
    draw("layout_box", &l, 300, 100, &mut fonts);
}

#[test]
fn layout_text_wrap_and_ellipsis() {
    let mut fonts = fonts();
    let para = "Spindle A stopped at 14:32 because the vibration stayed above the limit for more than ten seconds.";
    let mut l = Layout::new();
    let root = l.add(None, Kind::Box, Style::default());
    let col =
        l.add(Some(root), Kind::Column, Style { gap: 10.0, ..Style::at(10.0, 10.0) }.size(Dim::Px(180.0), Dim::Auto));
    let wrap = l.add(
        Some(col),
        Kind::Text(TextStyle { text: para.into(), size: 13.0, weight: 400.0, wrap: true, lines: None }),
        Style::default(),
    );
    let cut = l.add(
        Some(col),
        Kind::Text(TextStyle { text: para.into(), size: 13.0, weight: 400.0, wrap: true, lines: Some(2) }),
        Style::default(),
    );
    l.compute(root, 200.0, 220.0, &mut glidepane::measure_with(&mut fonts));
    let (one_line_h, lines) = {
        let (_, h, n) = fonts.measure(para, Some(180.0), 13.0, 400.0, None);
        (h / n as f32, n)
    };
    assert!(lines >= 4, "the paragraph wraps: {lines} lines");
    assert!(l.frame(wrap).w <= 180.0 && near(l.frame(wrap).h, (one_line_h * lines as f32).ceil()));
    assert!(l.frame(cut).h <= 2.0 * one_line_h + 1.0, "two lines only: {:?}", l.frame(cut));
    let shown = fonts.fit(para, l.frame(cut).w, 13.0, 400.0, 2);
    assert!(shown.ends_with('…') && shown.len() < para.len(), "{shown}");
    assert!(fonts.measure(&shown, Some(l.frame(cut).w), 13.0, 400.0, None).2 <= 2);
    // a very long text: only its start is shaped, with the same result
    let long = para.repeat(4000);
    let t = std::time::Instant::now();
    assert_eq!(fonts.fit(&long, l.frame(cut).w, 13.0, 400.0, 2), fonts.fit(para, l.frame(cut).w, 13.0, 400.0, 2));
    let w = l.frame(cut).w;
    assert_eq!(
        fonts.measure(&long, Some(w), 13.0, 400.0, Some(2)).1,
        fonts.measure(para, Some(w), 13.0, 400.0, Some(2)).1
    );
    assert!(t.elapsed().as_secs_f64() < 5.0, "long text took {:?}", t.elapsed());
    draw("layout_text", &l, 200, 220, &mut fonts);
}
