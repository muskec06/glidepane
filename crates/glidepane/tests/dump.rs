//! phase-2/06a: scene dump. A golden dump of the Controls screen, and the
//! dump following input, theme and `if`.

use glidepane::demo;
use glidepane::ui::Ui;
use std::path::Path;

fn load(file: &str, screen: Option<&str>) -> Ui {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui").join(file);
    let mut ui = Ui::load(&path, screen, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui.frame(1000.0);
    ui
}

/// Checks that `s` is one JSON value; returns the number of objects in it.
fn json(s: &str) -> usize {
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }
    fn string(b: &[u8], i: &mut usize) {
        assert_eq!(b[*i], b'"', "string at {i}");
        *i += 1;
        while b[*i] != b'"' {
            *i += if b[*i] == b'\\' { 2 } else { 1 };
        }
        *i += 1;
    }
    fn value(b: &[u8], i: &mut usize, objects: &mut usize) {
        ws(b, i);
        match b[*i] {
            b'{' | b'[' => {
                let (obj, close) = if b[*i] == b'{' { (true, b'}') } else { (false, b']') };
                *objects += obj as usize;
                *i += 1;
                ws(b, i);
                if b[*i] == close {
                    *i += 1;
                    return;
                }
                loop {
                    if obj {
                        ws(b, i);
                        string(b, i);
                        ws(b, i);
                        assert_eq!(b[*i], b':', "':' at {i}");
                        *i += 1;
                    }
                    value(b, i, objects);
                    ws(b, i);
                    if b[*i] == b',' {
                        *i += 1;
                    } else {
                        assert_eq!(b[*i], close, "end at {i}");
                        *i += 1;
                        return;
                    }
                }
            }
            b'"' => string(b, i),
            _ => {
                let start = *i;
                while *i < b.len() && !b",]} \n".contains(&b[*i]) {
                    *i += 1;
                }
                let word = std::str::from_utf8(&b[start..*i]).unwrap();
                assert!(
                    ["true", "false", "null"].contains(&word) || word.parse::<f64>().is_ok(),
                    "{word:?} at {start}"
                );
            }
        }
    }
    let (b, mut i, mut objects) = (s.as_bytes(), 0, 0);
    value(b, &mut i, &mut objects);
    ws(b, &mut i);
    assert_eq!(i, b.len(), "trailing text");
    objects
}

#[test]
fn controls_dump_matches_the_golden_file() {
    let ui = load("controls.gp", None);
    let d = ui.dump();
    json(&d);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../snapshots/dump_controls.json");
    if std::env::var_os("GLIDEPANE_UPDATE_SNAPSHOTS").is_some_and(|v| v == "1") || !path.exists() {
        std::fs::write(&path, d.clone() + "\n").unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap();
    assert_eq!(d, want.trim_end(), "dump differs from snapshots/dump_controls.json");
}

#[test]
fn dump_follows_input_theme_and_if() {
    let mut ui = load("controls.gp", None);
    let d = ui.dump();
    assert!(d.starts_with("{\"screen\":\"Controls\",\"size\":[400,300],\"theme\":\"dark\""), "{}", &d[..80]);
    assert!(d.contains("\"values\":{\"clicks\":0,\"feed\":0.5,\"log\":true,\"pump\":false,\"unit\":0}"));
    assert!(d.contains(
        "\"box\":[20,20,112,40],\"component\":\"Button\",\"params\":{\"disabled\":false,\"icon\":\"\",\"kind\":\"primary\",\"label\":\"Start\",\"large\":false}"
    ));
    assert!(d.contains("\"text\":\"Start\""));
    assert!(d.contains("\"fill\":[\"disabled\",\"$panel\",\"main\",\"down\",\"base\",\"over\",\"plain\"]"));
    // hover and click
    ui.pointer(70.0, 40.0, false);
    ui.pointer(70.0, 40.0, true);
    ui.pointer(70.0, 40.0, false);
    ui.frame(2000.0);
    let d = ui.dump();
    assert!(d.contains("\"clicks\":1"));
    assert!(
        d.contains("\"handlers\":[\"click\"],\"focusable\":true,\"focused\":true,\"hovered\":true,\"pressed\":false")
    );
    // the theme's values
    ui.set_theme("light", 0.0);
    ui.frame(3000.0);
    let d = ui.dump();
    assert!(d.contains("\"theme\":\"light\""));
    assert!(d.contains("\"fill\":\"#00664e\""), "the primary Button in the light accent");
    // a closed dialog is hidden; open it, and its elements are in the dump
    let mut ui = load("overlays.gp", None);
    let closed = ui.dump();
    let n_closed = json(&closed);
    let hidden = |d: &str| d.rsplit("\"hidden\":").next().unwrap().trim_end_matches('}').parse::<usize>().unwrap();
    assert!(hidden(&closed) > 0);
    assert!(!closed.contains("\"text\":\"Stop the line?\""));
    ui.set("ask", true);
    ui.frame(2000.0);
    ui.frame(3000.0);
    let open = ui.dump();
    assert!(json(&open) > n_closed);
    assert!(hidden(&open) < hidden(&closed));
    assert!(open.contains("\"text\":\"Stop the line?\""));
    assert!(ui.dump_screen("Nope").is_none());
}
