//! The docs are checked. Every `gp` and `rust` code block in the
//! guides and the README (and every `ini` block) is a file (named by `<!-- file: PATH -->` on the line
//! before it) that equals the block; every guide example loads, has no lints
//! (except `*-bad.gp`, which must have some) and renders to its snapshot; every
//! relative link in the docs points to a file that exists.

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::{Path, PathBuf};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// The Markdown files that are checked: README and docs/guide.
fn pages() -> Vec<PathBuf> {
    let mut v = vec![root().join("README.md"), root().join("docs/mcp.md")];
    let mut guide: Vec<PathBuf> =
        std::fs::read_dir(root().join("docs/guide")).unwrap().map(|e| e.unwrap().path()).collect();
    guide.sort();
    v.extend(guide.into_iter().filter(|p| p.extension().is_some_and(|e| e == "md")));
    v
}

/// (language, text, file named before it, line) of each fenced block.
fn blocks(md: &str) -> Vec<(String, String, Option<String>, usize)> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        if let Some(lang) = lines[i].strip_prefix("```") {
            let file = lines[..i]
                .iter()
                .rev()
                .find(|l| !l.trim().is_empty())
                .and_then(|l| l.trim().strip_prefix("<!-- file: "))
                .and_then(|l| l.strip_suffix(" -->"))
                .map(str::to_string);
            let start = i + 1;
            i += 1;
            while i < lines.len() && !lines[i].starts_with("```") {
                i += 1;
            }
            let mut text = lines[start..i.min(lines.len())].join("\n");
            text.push('\n');
            out.push((lang.trim().to_string(), text, file, start));
        }
        i += 1;
    }
    out
}

#[test]
fn code_blocks_are_files() {
    let mut checked = 0;
    for page in pages() {
        let md = std::fs::read_to_string(&page).unwrap();
        for (lang, text, file, line) in blocks(&md) {
            let at = format!("{}:{line}", page.display());
            match lang.as_str() {
                "gp" | "rust" | "ini" => {
                    let file =
                        file.unwrap_or_else(|| panic!("{at}: a {lang} block needs `<!-- file: PATH -->` before it"));
                    let on_disk = std::fs::read_to_string(root().join(&file))
                        .unwrap_or_else(|e| panic!("{at}: cannot read {file}: {e}"));
                    assert_eq!(text, on_disk, "{at}: the block differs from {file}");
                    checked += 1;
                }
                // Commands and output: every guide file they name must exist.
                "bash" | "text" | "json" | "" => {
                    for w in text.split_whitespace().filter(|w| w.contains("examples/guide/")) {
                        let w = w.trim_matches(|c: char| !(c.is_alphanumeric() || c == '/' || c == '.' || c == '-'));
                        assert!(root().join(w).exists(), "{at}: names {w}, which does not exist");
                    }
                }
                _ => panic!("{at}: unknown block language `{lang}`"),
            }
        }
    }
    assert!(checked >= 8, "only {checked} file blocks");
}

fn guide_files() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root().join("examples/guide"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "gp"))
        .collect();
    v.sort();
    v
}

#[test]
fn guide_examples_load_lint_and_render() {
    let files = guide_files();
    assert!(files.len() >= 7, "{files:?}");
    for path in files {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let mut ui = Ui::load(&path, None, demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{name}: {}", glidepane_lang::errors_json(&e)));
        ui.frame(0.0);
        ui.frame(1000.0);
        let lints = ui.lint();
        if name.ends_with("-bad") {
            assert!(!lints.is_empty(), "{name} should have lints");
        } else {
            assert!(lints.is_empty(), "{name}: {}", glidepane::ui::lints_json(&lints));
        }
        let s = ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        assert_snapshot(&format!("guide_{}", name.replace('-', "_")), &pm, ARCH);
    }
}

#[test]
fn links_point_to_files() {
    let mut pages = pages();
    for d in ["docs"] {
        for e in std::fs::read_dir(root().join(d)).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|e| e == "md") && !pages.contains(&p) {
                pages.push(p);
            }
        }
    }
    let mut n = 0;
    for page in pages {
        let md = std::fs::read_to_string(&page).unwrap();
        let dir = page.parent().unwrap();
        for part in md.split("](").skip(1) {
            let Some(end) = part.find(')') else { continue };
            let target = part[..end].split('#').next().unwrap();
            if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            assert!(dir.join(target).exists(), "{}: link to {target}, which does not exist", page.display());
            n += 1;
        }
    }
    assert!(n > 10, "only {n} links");
}

/// `@kit` names only the built-in files: no escapes, no other names.
#[test]
fn builtin_kit_is_closed() {
    let dir = std::env::temp_dir().join(format!("gp-docs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (bad, want) in [
        ("@kit/../Cargo.toml", "no built-in file"),
        ("@kit/missing.gp", "no built-in file"),
        ("@other", "no built-in file"),
    ] {
        let f = dir.join("bad.gp");
        std::fs::write(&f, format!("use \"{bad}\"\nscreen S {{ size: 10, 10 }}\n")).unwrap();
        let Err(e) = Ui::load(&f, None, demo::shared_fonts().unwrap()) else { panic!("{bad} loaded") };
        let json = glidepane_lang::errors_json(&e);
        assert!(json.contains(want), "{bad}: {json}");
    }
    let f = dir.join("part.gp");
    std::fs::write(&f, "use \"@kit/input.gp\"\nuse \"@kit/theme.gp\"\nscreen S { size: 200, 60; fill: $bg; Button { label: \"Go\" } }\n").unwrap();
    assert!(Ui::load(&f, None, demo::shared_fonts().unwrap()).is_ok());
    std::fs::remove_dir_all(&dir).ok();
}
