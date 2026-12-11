//! Hostile `.gp` files and MCP requests (pre-release review §A): each one is
//! refused with an error or runs within a time limit; none crashes the
//! process or exhausts memory. Run through the binary, so a crash or an
//! abort shows as a failed exit, not as a dead test runner.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_glidepane");

fn file(tag: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("glidepane-hostile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{tag}.gp"));
    std::fs::write(&p, text).unwrap();
    p
}

/// Renders `text`: exit 0 (drawn) or 1 (refused with errors), within 10 s.
/// Returns stdout.
fn render(tag: &str, text: &str) -> String {
    let p = file(tag, text);
    let start = Instant::now();
    let mut child = Command::new(BIN)
        .args(["render", p.to_str().unwrap(), "--png", "/dev/null"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let out = child.wait_with_output().unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            assert!(
                matches!(status.code(), Some(0 | 1)),
                "{tag}: exit {status:?}\n{stdout}\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
            return stdout;
        }
        if start.elapsed() > Duration::from_secs(10) {
            child.kill().unwrap();
            panic!("{tag}: still running after 10 s");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn drawn(out: String) {
    assert!(out.contains("\"ok\":true"), "{out}");
}

fn screen(body: &str) -> String {
    format!("screen A {{\n  size: 200, 100\n{body}\n}}\n")
}

#[test]
fn string_doubling_is_capped() {
    let mut b = String::from("  prop p0: string = \"ab\"\n");
    for i in 1..40 {
        b += &format!("  prop p{i}: string = p{} + p{}\n", i - 1, i - 1);
    }
    b += "  text p39 { at: 0, 0 }";
    drawn(render("dbl", &screen(&b)));
}

#[test]
fn nested_repeats_hit_the_element_limit() {
    let out = render(
        "rep",
        &screen("  repeat a in 999 + 1 { repeat b in 999 + 1 { repeat c in 999 + 1 { rect { size: 1, 1 } } } }"),
    );
    assert!(out.contains("\"limit\""), "{out}");
    let mut b = String::from("  in items: list<int> = []\n  ");
    for v in ["a", "b", "c", "d", "e"] {
        b += &format!("repeat {v} in items {{ ");
    }
    b += "rect { size: 1, 1 }";
    b += &" }".repeat(5);
    let out = render("rep2", &screen(&b));
    assert!(out.contains("\"limit\""), "{out}");
    let deep = format!("  {}rect {{ size: 1, 1 }}{}", "repeat x in 10000 { ".repeat(5), " }".repeat(5));
    let out = render("rep3", &screen(&deep));
    assert!(out.contains("\"limit\""), "{out}");
}

#[test]
fn parameter_chains_are_evaluated_once() {
    let n = 30;
    let mut t = String::new();
    for i in 0..n {
        let inner =
            if i + 1 < n { format!("C{} {{ x: x + x + x }}", i + 1) } else { "rect { size: x / 1000000, 1 }".into() };
        t += &format!("component C{i}(x: float) group {{ {inner} }}\n");
    }
    t += &screen("  C0 { x: 1 }");
    drawn(render("params", &t));
    let mut d = String::from("component D(p0: float = 1");
    for i in 1..n {
        d += &format!(", p{i}: float = p{} + p{} + p{}", i - 1, i - 1, i - 1);
    }
    d += &format!(") rect {{ size: p{} / 1000000, 1 }}\n", n - 1);
    d += &screen("  D {}");
    drawn(render("defaults", &d));
}

#[test]
fn component_graphs_are_checked_in_linear_time() {
    let n = 28;
    let mut t = String::new();
    for i in 0..n {
        let body = if i + 1 < n { format!("C{} {{}}; C{} {{}}", i + 1, i + 1) } else { String::new() };
        t += &format!("component C{i}() group {{ {body} }}\n");
    }
    t += &screen("  C0 {}");
    let out = render("wide", &t);
    assert!(out.contains("\"limit\""), "{out}");
    let mut chain = String::new();
    for i in 0..3000 {
        chain += &format!("component K{i}() group {{ K{} {{}} }}\n", i + 1);
    }
    chain += "component K3000() group {}\n";
    chain += &screen("  K0 {}");
    let out = render("chain", &chain);
    assert!(out.contains("\"limit\""), "{out}");
}

#[test]
fn numbers_and_geometry_stay_finite() {
    let out = render("inf", &screen(&format!("  rect {{ at: {}, 0; size: 1, 1 }}", "9".repeat(320))));
    assert!(out.contains("number too large"), "{out}");
    drawn(render("clamp", &screen("  prop z: float = 0\n  text \"x\" { at: clamp(1, z / z, z / z), 0 }")));
    drawn(render("arc", &screen("  path { d: arc(50, 50, 10, 0deg, 100000000000deg); stroke: 1 #ffffff }")));
    drawn(render("arc2", &screen("  path { d: arc(50, 50, 100000000000, 0deg, 360deg); stroke: 1 #ffffff }")));
    drawn(render("grid", &screen("  grid { columns: 3; rect { cell: 65535, 65535, 65535, 65535; size: 1, 1 } }")));
    let out = render("size", "screen A {\n  size: 60000, 60000\n}\n");
    assert!(out.contains("screen size"), "{out}");
}

#[test]
fn bad_mcp_lines_get_errors_and_the_server_goes_on() {
    let mut child = Command::new(BIN).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"\xff\xfe\n").unwrap();
    input.write_all(&vec![b'x'; 9 << 20]).unwrap();
    input.write_all(b"\n").unwrap();
    input.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}\n").unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(lines[0].contains("not UTF-8"), "{}", lines[0]);
    assert!(lines[1].contains("longer than"), "{}", lines[1]);
    assert!(lines[2].contains("\"id\":7") && lines[2].contains("\"result\""), "{}", lines[2]);
}

#[test]
fn a_missing_file_outside_looks_like_an_existing_one() {
    let a = render("out1", "use \"/etc/passwd\"\nscreen A { size: 10, 10 }\n");
    let b = render("out2", "use \"/etc/no-such-file-here.gp\"\nscreen A { size: 10, 10 }\n");
    assert!(a.contains("outside the allowed folders") && b.contains("outside the allowed folders"), "{a}\n{b}");
}
