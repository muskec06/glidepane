//! The `glidepane` command (phase-2/07). Every command runs the tools of
//! the library's `session::Session`, as the MCP server does:
//!
//!   glidepane check FILE [--screen S] [--theme T] [--at MS]   load errors and lints
//!   glidepane lint FILE [...]                                   lints only
//!   glidepane dump FILE [...]                                   scene dump
//!   glidepane render FILE --png OUT [...]                       PNG at time MS
//!   glidepane mcp [--allow-dir DIR]...                          MCP server on stdio
//!   glidepane run FILE [--screen S] [--theme T] [--device DEV] [--mode WxH]
//!                 [--rotate 0|90|180|270] [--frames N] [--seconds S] [--grab OUT]
//!                 [--input /dev/input/eventN]... [--no-input] [--touch-rotate 0|90|180|270]
//!                                                               on a display, DRM/KMS (Linux)
//!
//! Results are JSON on stdout, logs on stderr. Exit code 1: load errors or
//! lints (check, lint); 2: wrong use.

use glidepane::session::{SETTLE_MS, Session};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: glidepane check|lint|dump FILE [--screen S] [--theme T] [--at MS]
       glidepane render FILE --png OUT [--screen S] [--theme T] [--at MS]
       glidepane mcp [--allow-dir DIR]...   (default: the current folder)
       glidepane run FILE [--screen S] [--theme T] [--device /dev/dri/cardN] [--mode WxH]
                     [--rotate 0|90|180|270] [--frames N] [--seconds S] [--grab OUT.png]
                     [--input /dev/input/eventN]... [--no-input] [--touch-rotate 0|90|180|270]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("glidepane: {e}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn val<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let cmd = args.first().map(String::as_str).unwrap_or_default();
    if cmd == "mcp" {
        let mut dirs: Vec<PathBuf> =
            args.iter().zip(args.iter().skip(1)).filter(|(f, _)| *f == "--allow-dir").map(|(_, d)| d.into()).collect();
        if dirs.is_empty() {
            dirs.push(std::env::current_dir().map_err(|e| e.to_string())?);
        }
        let session = Session::new(&dirs)?;
        eprintln!(
            "glidepane mcp: serving on stdio; allowed: {}",
            dirs.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")
        );
        let stdin = std::io::stdin();
        glidepane::mcp::serve(session, stdin.lock(), std::io::stdout()).map_err(|e| e.to_string())?;
        return Ok(ExitCode::SUCCESS);
    }
    if matches!(cmd, "-h" | "--help" | "help") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    if cmd == "--version" {
        println!("glidepane {}", env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }
    if cmd == "run" {
        return run_display(args);
    }
    if !matches!(cmd, "check" | "lint" | "dump" | "render") {
        return Err(format!("unknown command `{cmd}`"));
    }
    let file = args.get(1).filter(|f| !f.starts_with("--")).ok_or("FILE is missing")?;
    // a command may read the file's own folder only
    let path = Path::new(file);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut s = Session::new(&[dir.to_path_buf()])?;
    let mut load = json!({"path": path.canonicalize().map_err(|e| format!("{file}: {e}"))?.to_string_lossy()});
    for k in ["screen", "theme"] {
        if let Some(v) = val(args, &format!("--{k}")) {
            load[k] = json!(v);
        }
    }
    let loaded = s.call("load", &load)?;
    if loaded.error {
        println!("{}", loaded.json);
        return Ok(ExitCode::from(1));
    }
    if let Some(at) = val(args, "--at") {
        let at: f64 = at.parse().map_err(|e| format!("--at: {e}"))?;
        s.call("frame", &json!({"at": at.max(SETTLE_MS)}))?;
    }
    let print = |v: &Value| println!("{v}");
    match cmd {
        "check" | "lint" => {
            let l = s.call("lint", &json!({}))?.json;
            let clean = l["ok"] == json!(true);
            if cmd == "check" {
                print(
                    &json!({"ok": clean, "errors": [], "lints": l["lints"], "screen": loaded.json["screen"], "screens": loaded.json["screens"]}),
                );
            } else {
                print(&l);
            }
            Ok(if clean { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        "dump" => {
            print(&s.call("dump", &json!({}))?.json);
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            let out = val(args, "--png").ok_or("render needs --png OUT")?;
            let shot = s.call("screenshot", &json!({}))?;
            std::fs::write(out, shot.png.unwrap_or_default()).map_err(|e| format!("{out}: {e}"))?;
            print(&json!({"ok": true, "png": out, "width": shot.json["width"], "height": shot.json["height"]}));
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// `glidepane run`: the screen on a display through DRM/KMS (phase-3/02).
fn run_display(args: &[String]) -> Result<ExitCode, String> {
    use glidepane::kms::{Options, Rotation};
    let file = args.get(1).filter(|f| !f.starts_with("--")).ok_or("FILE is missing")?;
    let num = |flag: &str| -> Result<Option<f64>, String> {
        val(args, flag).map(|v| v.parse::<f64>().map_err(|e| format!("{flag}: {e}"))).transpose()
    };
    let mode = match val(args, "--mode") {
        Some(m) => {
            let (w, h) = m.split_once('x').ok_or("--mode: WxH, e.g. 1024x768")?;
            Some((w.parse().map_err(|_| "--mode: WxH")?, h.parse().map_err(|_| "--mode: WxH")?))
        }
        None => None,
    };
    let rotation =
        Rotation::from_degrees(num("--rotate")?.unwrap_or(0.0) as u32).ok_or("--rotate: 0, 90, 180 or 270")?;
    let opts = Options {
        device: val(args, "--device").map(PathBuf::from),
        mode,
        rotation,
        frames: num("--frames")?.map(|n| n as u64),
        seconds: num("--seconds")?,
        grab: val(args, "--grab").map(PathBuf::from),
        input: args.iter().zip(args.iter().skip(1)).filter(|(f, _)| *f == "--input").map(|(_, d)| d.into()).collect(),
        no_input: args.iter().any(|a| a == "--no-input"),
        touch_rotation: Rotation::from_degrees(num("--touch-rotate")?.unwrap_or(0.0) as u32)
            .ok_or("--touch-rotate: 0, 90, 180 or 270")?,
    };
    let path = Path::new(file);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let dir = dir.canonicalize().map_err(|e| format!("{file}: {e}"))?;
    let fonts = glidepane::demo::shared_fonts()?;
    let mut ui = match glidepane::ui::Ui::load_in(path, val(args, "--screen"), fonts, Some(&[dir])) {
        Ok(ui) => ui,
        Err(e) => {
            println!("{}", glidepane_lang::errors_json(&e));
            return Ok(ExitCode::from(1));
        }
    };
    if let Some(t) = val(args, "--theme") {
        if !ui.set_theme(t, 0.0) {
            return Err(format!("no theme `{t}`; the files define: {}", ui.themes().join(", ")));
        }
    }
    #[cfg(target_os = "linux")]
    {
        match glidepane::kms::run(&mut ui, &opts) {
            Ok(line) => {
                println!("{line}");
                Ok(ExitCode::SUCCESS)
            }
            Err(e) => {
                eprintln!("glidepane run: {e}");
                Ok(ExitCode::from(1))
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (ui, opts);
        Err("`run` needs Linux DRM/KMS".into())
    }
}
