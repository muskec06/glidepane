//! phase-2/06b: lints. Each rule has a failing and a passing file in
//! tests/lint/; every example screen is free of lints in every theme.

use glidepane::demo;
use glidepane::ui::{Lint, Ui};
use std::path::Path;

fn load(path: &Path, screen: Option<&str>) -> Ui {
    let mut ui = Ui::load(path, screen, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(2000.0);
    ui
}

fn show(lints: &[Lint]) -> String {
    lints
        .iter()
        .map(|l| format!("{} {:?} {:?}: {}", l.rule, l.element, l.source, l.message))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Screens built from the kit (crates/glidepane/kit/) follow every theme; the
/// dashboard and the kit design sheet (kit.gp) are drawn for the dark theme.
const KIT: &[&str] = &["controls.gp", "display.gp", "overlays.gp", "scrolling.gp", "gallery.gp", "kitbench.gp"];
const OTHER: &[&str] = &["dashboard.gp", "kit.gp", "effects.gp", "motion.gp", "pages.gp"];

#[test]
fn examples_have_no_lints() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui");
    let mut found = vec![];
    let mut checked = 0;
    for f in KIT.iter().chain(OTHER) {
        let path = dir.join(f);
        for n in glidepane_lang_screens(&path) {
            // each screen on its own, at its own size
            let mut ui = load(&path, Some(&n));
            let all = ui.themes();
            let themes = if KIT.contains(f) { all } else { all.into_iter().take(1).collect() };
            for theme in themes.iter().map(String::as_str).chain(themes.is_empty().then_some("-")) {
                ui.set_theme(theme, 0.0);
                ui.frame(7000.0);
                checked += 1;
                for l in ui.lint() {
                    found.push(format!("{f} {n} {theme}: {} {:?} {:?}: {}", l.rule, l.element, l.source, l.message));
                }
            }
        }
    }
    found.dedup();
    assert!(checked > 30, "{checked}");
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn glidepane_lang_screens(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter_map(|l| l.strip_prefix("screen "))
        .map(|l| l.split_whitespace().next().unwrap().to_string())
        .collect()
}

fn lints_of(file: &str) -> Vec<Lint> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lint").join(file);
    load(&path, None).lint()
}

#[test]
fn each_rule_fails_and_passes() {
    for (rule, file, n) in [
        ("text-fit", "text_fit", 1),
        ("contrast", "contrast", 1),
        ("target-size", "target_size", 1),
        ("off-screen", "off_screen", 1),
        ("unused", "unused", 3),
    ] {
        let bad = lints_of(&format!("{file}_bad.gp"));
        assert_eq!(bad.len(), n, "{file}_bad.gp:\n{}", show(&bad));
        assert!(bad.iter().all(|l| l.rule == rule), "{file}_bad.gp:\n{}", show(&bad));
        let ok = lints_of(&format!("{file}_ok.gp"));
        assert!(ok.is_empty(), "{file}_ok.gp:\n{}", show(&ok));
    }
}

#[test]
fn lints_name_the_element_and_place() {
    let bad = lints_of("text_fit_bad.gp");
    assert_eq!(bad[0].element, Some(0));
    assert_eq!(bad[0].at.map(|b| b[2]), Some(60.0));
    assert!(bad[0].message.contains("\"Coolant pump\""), "{}", bad[0].message);
    let json = glidepane::ui::lints_json(&bad);
    assert!(json.starts_with("[{\"rule\":\"text-fit\",\"message\":"), "{json}");
    let unused = lints_of("unused_bad.gp");
    let src: Vec<String> = unused.iter().filter_map(|l| l.source.clone()).collect();
    assert!(src.iter().any(|s| s.ends_with("unused_bad.gp:2:30")), "{src:?}");
    assert!(unused.iter().any(|l| l.message.contains("`in speed` of screen S")));
    let off = lints_of("off_screen_bad.gp");
    assert!(off[0].message.contains("partly outside the 200x100 screen"), "{}", off[0].message);
}
