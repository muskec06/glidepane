//! Checks a .gp file (and the files it uses) and prints the result as JSON:
//!   gp_check file.gp            {"ok":true,"elements":N,"screens":[..]} or {"ok":false,"errors":[..]}
//!   gp_check --schema           the language schema
//!   gp_check --bench N file.gp  load time (read + parse + check + expand), N runs
use glidepane_lang::{Loader, errors_json, schema_json};
use std::path::Path;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--schema") {
        println!("{}", schema_json());
        return;
    }
    let (runs, file) = match args.as_slice() {
        [f] => (0, f.clone()),
        [flag, n, f] if flag == "--bench" => (n.parse().expect("N"), f.clone()),
        _ => {
            eprintln!("usage: gp_check file.gp | --schema | --bench N file.gp");
            std::process::exit(2);
        }
    };
    let path = Path::new(&file);
    let loader = match Loader::for_file(path) {
        Ok(l) => l.with_builtin(&kit().iter().map(|(n, s)| (n.as_str(), s.as_str())).collect::<Vec<_>>()),
        Err(e) => {
            println!("{{\"ok\":false,\"errors\":{}}}", errors_json(&[e]));
            std::process::exit(1);
        }
    };
    match loader.load(path) {
        Err(errs) => {
            for e in &errs {
                eprintln!("{e}");
            }
            println!("{{\"ok\":false,\"errors\":{}}}", errors_json(&errs));
            std::process::exit(1);
        }
        Ok(p) if runs == 0 => {
            let screens: Vec<String> = p.screens.iter().map(|s| format!("\"{}\"", s.0)).collect();
            println!(
                "{{\"ok\":true,\"files\":{},\"elements\":{},\"screens\":[{}]}}",
                p.files.len(),
                p.elements,
                screens.join(",")
            );
        }
        Ok(p) => {
            let bytes: usize = p.files.iter().map(|f| f.source.text.len()).sum();
            let mut t: Vec<f64> = (0..runs)
                .map(|_| {
                    let s = Instant::now();
                    std::hint::black_box(loader.load(path).ok());
                    s.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            t.sort_by(f64::total_cmp);
            println!(
                "{{\"mode\":\"load\",\"file\":\"{}\",\"files\":{},\"bytes\":{bytes},\"elements\":{},\"runs\":{runs},\"median_ms\":{:.4},\"p99_ms\":{:.4},\"note\":\"read + parse + check + expand, files from the OS cache\"}}",
                file,
                p.files.len(),
                p.elements,
                t[t.len() / 2],
                t[((t.len() - 1) as f64 * 0.99) as usize]
            );
        }
    }
}

/// The kit of crates/glidepane/kit as `@kit/...` (read from the source tree:
/// this example runs in the workspace).
fn kit() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../glidepane/kit");
    let mut out = vec![(
        "@kit/all.gp".to_string(),
        "use \"theme.gp\"\nuse \"input.gp\"\nuse \"display.gp\"\nuse \"overlay.gp\"\n".to_string(),
    )];
    for f in ["theme", "input", "display", "overlay"] {
        if let Ok(s) = std::fs::read_to_string(dir.join(format!("{f}.gp"))) {
            out.push((format!("@kit/{f}.gp"), s));
        }
    }
    out
}
