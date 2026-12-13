//! phase-2/05: hot reload. The example files are copied to a temporary
//! folder, edited, and reloaded; values, screen, theme and callbacks stay,
//! a broken file keeps the old UI.

use glidepane::demo;
use glidepane::ui::Ui;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// A fresh copy of examples/ui/`screen` with the kit as files beside it
/// (theme.gp, kit/), so that kit edits can be reloaded too.
fn copy(tag: &str, screen: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("glidepane-reload-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("kit")).unwrap();
    std::fs::copy(root.join("kit/theme.gp"), dir.join("theme.gp")).unwrap();
    for f in ["input.gp", "display.gp", "overlay.gp"] {
        std::fs::copy(root.join("kit").join(f), dir.join("kit").join(f)).unwrap();
    }
    let s = std::fs::read_to_string(root.join("../../examples/ui").join(screen)).unwrap();
    let s = s.replace("\"@kit/theme.gp\"", "\"theme.gp\"").replace("\"@kit/", "\"kit/");
    std::fs::write(dir.join(screen), s).unwrap();
    dir.join(screen)
}

fn load(path: &Path, screen: Option<&str>) -> Ui {
    let mut ui = Ui::load(path, screen, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(500.0);
    ui
}

fn edit(path: &Path, from: &str, to: &str) {
    let s = std::fs::read_to_string(path).unwrap();
    assert!(s.contains(from), "{from}");
    std::fs::write(path, s.replacen(from, to, 1)).unwrap();
}

fn click(ui: &mut Ui, x: f64, y: f64) {
    ui.pointer(x, y, true);
    ui.pointer(x, y, false);
}

fn num(ui: &Ui, n: &str) -> f64 {
    ui.get(n).map(|v| v.num()).unwrap_or(f64::NAN)
}

#[test]
fn reload_keeps_values_theme_and_callbacks() {
    let path = copy("keep", "controls.gp");
    let mut ui = load(&path, None);
    let started = Rc::new(Cell::new(0));
    let s = started.clone();
    ui.on("start", move |_| s.set(s.get() + 1));
    click(&mut ui, 70.0, 40.0);
    assert_eq!(started.get(), 1);
    click(&mut ui, 40.0, 92.0);
    assert_eq!(num(&ui, "clicks"), 1.0);
    assert_eq!(ui.get("pump").map(|v| v.truthy()), Some(true));
    assert!(ui.set_theme("light", 0.0));
    ui.frame(600.0);
    assert!(!ui.files_changed());

    edit(&path, "out feed: float = 0.5", "out feed: float = 0.5\n  out added: int = 7");
    assert!(ui.files_changed());
    let r = ui.reload(700.0).unwrap_or_else(|e| panic!("{}", e[0]));
    assert!(!ui.files_changed());
    assert_eq!(r.files, 3, "controls.gp, theme.gp, kit/input.gp");
    assert_eq!(r.kept, 5, "clicks, pump, log, unit, feed");
    assert!(r.ms > 0.0);
    assert_eq!(num(&ui, "clicks"), 1.0);
    assert_eq!(ui.get("pump").map(|v| v.truthy()), Some(true));
    assert_eq!(num(&ui, "added"), 7.0);
    assert_eq!(ui.theme(), Some("light"));
    // handlers and the app's callbacks still run
    click(&mut ui, 70.0, 40.0);
    assert_eq!(num(&ui, "clicks"), 2.0);
    assert_eq!(started.get(), 2);
    // an edit in a used file is seen too
    edit(&path.with_file_name("kit/input.gp"), "size: large ? 176 : 112", "size: large ? 176 : 120");
    assert!(ui.files_changed());
    ui.reload(800.0).unwrap();
    assert_eq!(num(&ui, "clicks"), 2.0);
}

#[test]
fn broken_file_keeps_the_old_ui() {
    let path = copy("broken", "controls.gp");
    let mut ui = load(&path, None);
    click(&mut ui, 70.0, 40.0);
    edit(&path, "Button { at: 20, 20;", "Button { at: (20, 20;");
    assert!(ui.files_changed());
    let errs = ui.reload(600.0).unwrap_err();
    assert!(errs[0].to_string().contains("controls.gp"), "{}", errs[0]);
    // reported once; the old UI still works
    assert!(!ui.files_changed());
    click(&mut ui, 70.0, 40.0);
    assert_eq!(num(&ui, "clicks"), 2.0);
    // an unknown name is a check error, also kept out
    edit(&path, "Button { at: (20, 20;", "Button { at: 20, 20; colr: #ffffff;");
    assert!(ui.reload(700.0).is_err());
    edit(&path, "colr: #ffffff; ", "");
    ui.reload(800.0).unwrap();
    assert_eq!(num(&ui, "clicks"), 2.0);
}

#[test]
fn reload_keeps_the_current_screen_and_drops_changed_types() {
    let path = copy("screen", "controls.gp");
    let mut ui = load(&path, Some("Controls"));
    click(&mut ui, 70.0, 40.0);
    assert!(ui.show("Fields", glidepane::ui::Transition::None));
    ui.frame(600.0);
    edit(&path, "out clicks: int = 0", "out clicks: string = \"none\"");
    let r = ui.reload(700.0).unwrap();
    assert_eq!(ui.current_screen(), "Fields");
    assert_eq!(ui.get("batch").map(|v| v.text()), Some("B-1042".into()));
    // `clicks` changed its type: it starts from its new default
    assert_eq!(ui.get("clicks").map(|v| v.text()), Some("none".into()));
    assert_eq!(r.kept, 7, "Controls: pump log unit feed; Fields: name sent batch");
}
