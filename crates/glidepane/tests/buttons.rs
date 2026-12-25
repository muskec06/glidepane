//! Icons (`icon("name")`, `Icon { name }`), Button with icon,
//! danger and large, HoldButton (`hold`, `on hold`), Segmented, TileButton
//! (examples/guide/kit-buttons.gp).

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::{Path, PathBuf};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn load_path(path: &Path) -> Ui {
    let mut ui = Ui::load(path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui
}

fn load() -> Ui {
    load_path(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/kit-buttons.gp"))
}

fn draw(ui: &Ui) -> Pixmap {
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    pm
}

fn write(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gp-buttons-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("s.gp");
    std::fs::write(&f, src).unwrap();
    f
}

fn num(ui: &Ui, name: &str) -> f64 {
    ui.get(name).unwrap().num()
}

#[test]
fn hold_confirms_only_after_its_time() {
    let mut ui = load();
    // the large Stop HoldButton (1500 ms) at 212, 80, 176 x 64
    let (x, y) = (300.0, 112.0);
    ui.frame(100.0);
    ui.pointer(x, y, true);
    ui.frame(900.0);
    ui.pointer(x, y, false); // released after 800 ms: nothing
    ui.frame(1000.0);
    assert_eq!(num(&ui, "stops"), 0.0);
    ui.frame(2000.0);
    ui.pointer(x, y, true);
    for t in [2500.0, 3000.0, 3400.0] {
        ui.frame(t);
        assert_eq!(num(&ui, "stops"), 0.0, "at {t}");
    }
    ui.frame(3600.0); // held 1600 ms
    assert_eq!(num(&ui, "stops"), 1.0);
    ui.frame(6000.0); // once per press
    ui.pointer(x, y, false);
    ui.frame(6100.0);
    assert_eq!(num(&ui, "stops"), 1.0);
    // dragged off the button before the time: nothing
    ui.pointer(x, y, true);
    ui.frame(6200.0);
    ui.pointer(x, 300.0, true);
    ui.frame(8000.0);
    ui.pointer(x, 300.0, false);
    assert_eq!(num(&ui, "stops"), 1.0);
}

#[test]
fn hold_by_keyboard() {
    let mut ui = load();
    let (x, y) = (300.0, 112.0);
    // focus the Stop button by pressing it briefly (it does not fire)
    ui.frame(100.0);
    ui.pointer(x, y, true);
    ui.pointer(x, y, false);
    ui.frame(200.0);
    assert_eq!(num(&ui, "stops"), 0.0);
    // Enter held 800 ms: nothing; repeats while held change nothing
    ui.key_down("Enter");
    ui.frame(500.0);
    ui.key_repeat("Enter");
    ui.frame(1000.0);
    ui.key_up("Enter");
    ui.frame(3000.0);
    assert_eq!(num(&ui, "stops"), 0.0);
    // held 1600 ms: confirmed once
    ui.key_down("Space");
    ui.frame(3500.0);
    ui.key_repeat("Space");
    ui.frame(4700.0);
    assert_eq!(num(&ui, "stops"), 1.0);
    ui.frame(6000.0);
    ui.key_up("Space");
    ui.frame(6100.0);
    assert_eq!(num(&ui, "stops"), 1.0);
    // a plain key press (no key up) on a hold button does not confirm
    ui.key("Enter");
    ui.frame(9000.0);
    assert_eq!(num(&ui, "stops"), 1.0);
}

#[test]
fn a_keyboard_hold_ends_with_its_key_and_its_focus() {
    let mut ui = load();
    ui.frame(100.0);
    ui.pointer(300.0, 112.0, true);
    ui.pointer(300.0, 112.0, false);
    ui.frame(200.0);
    // Shift came down during the hold: the release still ends it
    ui.key_down("Enter");
    ui.frame(500.0);
    ui.key_up("Shift+Enter");
    ui.frame(4000.0);
    assert_eq!(num(&ui, "stops"), 0.0);
    // the focus moves on during the hold: it does not confirm
    ui.key_down("Enter");
    ui.frame(4500.0);
    ui.key("Tab");
    ui.frame(8000.0);
    assert_eq!(num(&ui, "stops"), 0.0);
    ui.key_up("Enter");
}

#[test]
fn segmented_selects_and_icons_draw() {
    let mut ui = load();
    assert_eq!(num(&ui, "mode"), 1.0);
    // third segment of the first Segmented (24, 160; 96 + 3 per item)
    ui.pointer(24.0 + 3.0 + 2.0 * 99.0 + 48.0, 180.0, true);
    ui.pointer(24.0 + 3.0 + 2.0 * 99.0 + 48.0, 180.0, false);
    ui.frame(0.0);
    assert_eq!(num(&ui, "mode"), 2.0);
    // the power icon of the square Button (396, 24, 40 x 40) has stroke pixels
    let pm = draw(&ui);
    let bg = pm.pixel(398, 26);
    let inked = (407..425).flat_map(|x| (35..53).map(move |y| (x, y))).filter(|&(x, y)| pm.pixel(x, y) != bg).count();
    assert!(inked > 30, "{inked} icon pixels");
}

#[test]
fn every_icon_is_a_path_and_unknown_names_are_errors() {
    for (name, d) in glidepane_lang::icons::ICONS {
        let p = glidepane::core::kurbo::BezPath::from_svg(d).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let b = glidepane::core::kurbo::Shape::bounding_box(&p);
        assert!(
            b.x0 >= -0.5 && b.y0 >= -0.5 && b.x1 <= 24.5 && b.y1 <= 24.5 && b.width() + b.height() > 0.0,
            "{name}: {b:?}"
        );
    }
    let names: Vec<&str> = glidepane_lang::icons::ICONS.iter().map(|i| i.0).collect();
    assert!(names.windows(2).all(|w| w[0] < w[1]), "sorted for binary search");
    let f = write(
        "bad",
        "use \"@kit\"\nscreen S {\n  size: 100, 100\n  Icon { name: \"x\" }\n  path { d: icon(\"powr\"); stroke: 2 #ffffff }\n}\n",
    );
    let e = Ui::load(&f, None, demo::shared_fonts().unwrap()).err().expect("unknown icon is an error");
    let msg = e.iter().map(|e| format!("{e} {:?}", e.hint)).collect::<String>();
    assert!(msg.contains("unknown icon `powr`") && msg.contains("power"), "{msg}");
}

#[test]
fn buttons_in_three_themes() {
    let mut ui = load();
    for t in ["dark", "light", "contrast"] {
        assert!(ui.set_theme(t, 0.0));
        ui.frame(1000.0);
        assert!(ui.lint().is_empty(), "{t}: {:?}", ui.lint());
        assert_snapshot(&format!("buttons_{t}"), &draw(&ui), ARCH);
    }
}
