//! The `glidepane` command. Every command runs the tools of
//! the library's `session::Session`, as the MCP server does:
//!
//!   glidepane check FILE [--screen S] [--theme T] [--strings L] [--at MS] [--display WxH]   load errors and lints
//!   glidepane lint FILE [...]                                   lints only
//!   glidepane dump FILE [...]                                   scene dump
//!   glidepane render FILE --png OUT [...] [--scale K]           PNG at time MS
//!   glidepane mcp [--allow-dir DIR]...                          MCP server on stdio
//!   glidepane run FILE [--screen S] [--theme T] [--strings L] [--device DEV] [--mode WxH]
//!                 [--rotate 0|90|180|270] [--scale auto|fit|K] [--frames N] [--seconds S] [--grab OUT]
//!                 [--input /dev/input/eventN]... [--no-input] [--touch-rotate 0|90|180|270] [--stdin]
//!                                                               on a display, DRM/KMS (Linux)
//!
//! Results are JSON on stdout, logs on stderr. Exit code 1: load errors,
//! lints (check, lint) or a failure while running; 2: wrong use (unknown
//! command or flag, missing value), with the usage on stderr.

use glidepane::session::{SETTLE_MS, Session};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "usage: glidepane check|lint|dump FILE [--screen S] [--theme T] [--strings L] [--at MS] [--display WxH]
       glidepane render FILE --png OUT [--screen S] [--theme T] [--strings L] [--at MS] [--display WxH] [--scale K]
       glidepane fmt FILE... [--check]   (rewrites the files; --check only lists the ones it would change)
       glidepane mcp [--allow-dir DIR]...   (default: the current folder)
       glidepane run FILE [--screen S] [--theme T] [--strings L] [--device /dev/dri/cardN] [--mode WxH]
                     [--rotate 0|90|180|270] [--scale auto|fit|K] [--frames N] [--seconds S] [--grab OUT.png]
                     [--input /dev/input/eventN]... [--no-input] [--touch-rotate 0|90|180|270] [--stdin]";

/// Why a command stopped: wrong use (exit 2, usage shown) or a failure
/// while doing it (exit 1).
enum Fail {
    Usage(String),
    Run(String),
}

impl From<String> for Fail {
    fn from(e: String) -> Self {
        Fail::Run(e)
    }
}

impl From<&str> for Fail {
    fn from(e: &str) -> Self {
        Fail::Run(e.into())
    }
}

fn usage(e: impl Into<String>) -> Fail {
    Fail::Usage(e.into())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(Fail::Usage(e)) => {
            eprintln!("glidepane: {e}\n{USAGE}");
            ExitCode::from(2)
        }
        Err(Fail::Run(e)) => {
            eprintln!("glidepane: {e}");
            ExitCode::from(1)
        }
    }
}

/// Checks `args` after the command: at most `files` leading positional
/// arguments, then only `flags` (with a value) and `switches` (without).
/// `glidepane fmt`: whitespace only (glidepane_lang::format_source). Prints
/// `{"files":N,"changed":[..],"errors":[..]}`; exit 1 when --check finds a
/// file to change or a file does not parse.
fn fmt(args: &[String]) -> Result<ExitCode, Fail> {
    let check = args.iter().any(|a| a == "--check");
    if let Some(a) = args.iter().find(|a| a.starts_with("--") && *a != "--check") {
        return Err(usage(format!("unknown option `{a}`")));
    }
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.is_empty() {
        return Err(usage("FILE is missing"));
    }
    let (mut changed, mut errors) = (vec![], vec![]);
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
        match glidepane_lang::format_source(f, &text) {
            Ok(out) if out != text => {
                if !check {
                    std::fs::write(f, out).map_err(|e| format!("{f}: {e}"))?;
                }
                changed.push(f.to_string());
            }
            Ok(_) => {}
            Err(e) => errors.push(serde_json::from_str::<Value>(&e.to_json()).unwrap_or_default()),
        }
    }
    println!("{}", json!({"files": files.len(), "changed": changed, "errors": errors}));
    Ok(if !errors.is_empty() || (check && !changed.is_empty()) { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn check_args(args: &[String], files: usize, flags: &[&str], switches: &[&str]) -> Result<(), Fail> {
    let mut i = 0;
    while i < args.len() && i < files && !args[i].starts_with("--") {
        i += 1;
    }
    if files > 0 && i == 0 {
        return Err(usage("FILE is missing"));
    }
    while i < args.len() {
        let a = args[i].as_str();
        if flags.contains(&a) {
            match args.get(i + 1) {
                Some(v) if !v.starts_with("--") => i += 2,
                _ => return Err(usage(format!("{a} needs a value"))),
            }
        } else if switches.contains(&a) {
            i += 1;
        } else if a.starts_with('-') {
            return Err(usage(format!("unknown flag `{a}`")));
        } else {
            return Err(usage(format!("unexpected argument `{a}`")));
        }
    }
    Ok(())
}

fn val<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn run(args: &[String]) -> Result<ExitCode, Fail> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Err(usage("no command given"));
    };
    let rest = &args[1..];
    if cmd == "mcp" {
        check_args(rest, 0, &["--allow-dir"], &[])?;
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
    if matches!(cmd, "-V" | "--version") {
        println!("glidepane {}", env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }
    if cmd == "fmt" {
        return fmt(rest);
    }
    if cmd == "run" {
        check_args(
            rest,
            1,
            &[
                "--screen",
                "--theme",
                "--strings",
                "--device",
                "--mode",
                "--rotate",
                "--scale",
                "--frames",
                "--seconds",
                "--grab",
                "--input",
                "--touch-rotate",
            ],
            &["--no-input", "--stdin"],
        )?;
        return run_display(args);
    }
    match cmd {
        "check" | "lint" | "dump" => {
            check_args(rest, 1, &["--screen", "--theme", "--strings", "--at", "--display"], &[])?
        }
        "render" => {
            check_args(rest, 1, &["--screen", "--theme", "--strings", "--at", "--png", "--display", "--scale"], &[])?;
            if val(args, "--png").is_none() {
                return Err(usage("render needs --png OUT"));
            }
        }
        _ => return Err(usage(format!("unknown command `{cmd}`"))),
    }
    let file = &args[1];
    // a command may read the file's own folder only
    let path = Path::new(file);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut s = Session::new(&[dir.to_path_buf()])?;
    let mut load = json!({"path": path.canonicalize().map_err(|e| format!("{file}: {e}"))?.to_string_lossy()});
    for k in ["screen", "theme", "strings"] {
        if let Some(v) = val(args, &format!("--{k}")) {
            load[k] = json!(v);
        }
    }
    if let Some(d) = val(args, "--display") {
        let (w, h) = wxh(d).ok_or_else(|| usage("--display: WxH, e.g. 1280x800"))?;
        load["display"] = json!([w, h]);
    }
    if let Some(k) = val(args, "--scale") {
        load["scale"] = json!(k.parse::<f64>().map_err(|e| usage(format!("--scale: {e}")))?);
    }
    let loaded = s.call("load", &load)?;
    if loaded.error {
        println!("{}", loaded.json);
        return Ok(ExitCode::from(1));
    }
    if let Some(at) = val(args, "--at") {
        let at: f64 = at.parse().map_err(|e| usage(format!("--at: {e}")))?;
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

/// `WxH` (e.g. 1280x800) as two numbers.
fn wxh(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// `glidepane run`: the screen on a display through DRM/KMS.
fn run_display(args: &[String]) -> Result<ExitCode, Fail> {
    use glidepane::kms::{Options, Rotation, Scale};
    let file = &args[1];
    let num = |flag: &str| -> Result<Option<f64>, Fail> {
        val(args, flag).map(|v| v.parse::<f64>().map_err(|e| usage(format!("{flag}: {e}")))).transpose()
    };
    let mode = match val(args, "--mode") {
        Some(m) => Some(wxh(m).ok_or_else(|| usage("--mode: WxH, e.g. 1024x768"))?),
        None => None,
    };
    let scale = match val(args, "--scale").unwrap_or("auto") {
        "auto" => Scale::Auto,
        "fit" => Scale::Fit,
        k => Scale::Fixed(k.parse().map_err(|_| usage("--scale: auto, fit or a number"))?),
    };
    let rotation = Rotation::from_degrees(num("--rotate")?.unwrap_or(0.0) as u32)
        .ok_or_else(|| usage("--rotate: 0, 90, 180 or 270"))?;
    let mut opts = Options {
        device: val(args, "--device").map(PathBuf::from),
        mode,
        rotation,
        scale,
        frames: num("--frames")?.map(|n| n as u64),
        seconds: num("--seconds")?,
        grab: val(args, "--grab").map(PathBuf::from),
        input: args.iter().zip(args.iter().skip(1)).filter(|(f, _)| *f == "--input").map(|(_, d)| d.into()).collect(),
        no_input: args.iter().any(|a| a == "--no-input"),
        touch_rotation: Rotation::from_degrees(num("--touch-rotate")?.unwrap_or(0.0) as u32)
            .ok_or_else(|| usage("--touch-rotate: 0, 90, 180 or 270"))?,
        control: None,
    };
    let path = Path::new(file);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let dir = dir.canonicalize().map_err(|e| format!("{file}: {e}"))?;
    let fonts = glidepane::demo::shared_fonts()?;
    if args.iter().any(|a| a == "--stdin") {
        opts.control = Some(vec![dir.clone()]);
    }
    let mut ui = match glidepane::ui::Ui::load_in(path, val(args, "--screen"), fonts, Some(&[dir])) {
        Ok(ui) => ui,
        Err(e) => {
            println!("{}", glidepane_lang::errors_json(&e));
            return Ok(ExitCode::from(1));
        }
    };
    if let Some(t) = val(args, "--theme")
        && !ui.set_theme(t, 0.0)
    {
        return Err(Fail::Run(format!("no theme `{t}`; the files define: {}", ui.themes().join(", "))));
    }
    if let Some(t) = val(args, "--strings")
        && !ui.set_strings(t)
    {
        return Err(Fail::Run(format!("no strings `{t}`; the files define: {}", ui.strings_tables().join(", "))));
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
        Err(Fail::Run("`run` needs Linux DRM/KMS".into()))
    }
}
