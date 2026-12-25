//! examples/board: sysmon.py's lines drive sysmon.gp through the same
//! control path as `glidepane run --stdin`.

use glidepane::control::apply;
use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::{Path, PathBuf};

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/board").canonicalize().unwrap()
}

fn screen() -> Ui {
    Ui::load(&dir().join("sysmon.gp"), None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")))
}

#[test]
fn the_feeder_lines_apply() {
    if !Path::new("/proc/stat").exists() {
        return;
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "sysmon.py", "--count", "2", "--interval", "0.2"])
        .current_dir(dir())
        .output()
        .expect("python3");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    let mut ui = screen();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    for l in lines {
        apply(&mut ui, l, &[dir()]).unwrap_or_else(|e| panic!("{e}: {l}"));
    }
    ui.frame(0.0);
    ui.frame(1000.0);
    assert!(ui.lint().is_empty(), "{:?}", ui.lint());
}

#[test]
fn eight_busy_cores() {
    let mut ui = screen();
    let history: Vec<String> = (0..60).map(|i| format!("{:.2}", 0.35 + 0.3 * ((i as f64) / 6.0).sin().abs())).collect();
    let line = format!(
        r#"{{"set": {{"host": "am62x-sk", "uptime": "2 d 3 h 07 min", "cores": 8, "cpu": 0.72,
        "per_core": [0.95, 0.6, 0.71, 0.4, 0.88, 0.5, 0.66, 1.0], "history": [{}],
        "mem": 0.41, "mem_text": "0.8 of 2.0 GB", "temp": 78, "rx": 1240, "tx": 96}}}}"#,
        history.join(",")
    )
    .replace('\n', " ");
    apply(&mut ui, &line, &[dir()]).unwrap();
    ui.frame(0.0);
    ui.frame(1000.0);
    assert!(ui.lint().is_empty(), "{:?}", ui.lint());
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
    assert_snapshot("board_sysmon", &pm, ARCH);
}

#[test]
fn eight_cores_fit_the_panel() {
    let mut ui = screen();
    apply(&mut ui, r#"{"set": {"cores": 8, "per_core": [1, 1, 1, 1, 1, 1, 1, 1]}}"#, &[dir()]).unwrap();
    ui.frame(0.0);
    ui.frame(1000.0);
    // the last core's row ends inside the processor panel (68 + 396)
    let d = ui.dump();
    let pos = d.find("\"text\":\"7\"").expect("row of core 7");
    let b = d[..pos].rfind("\"box\":[").unwrap() + 7;
    let v: Vec<f64> = d[b..b + d[b..].find(']').unwrap()].split(',').map(|s| s.parse().unwrap()).collect();
    assert!(v[1] + v[3] <= 464.0 - 8.0, "{v:?}");
}
