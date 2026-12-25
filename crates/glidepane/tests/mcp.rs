//! The `glidepane` command and its MCP server, driven through
//! the protocol like an agent would: build a screen in a folder, load it,
//! fix what `load` and `lint` report, use it, look at it as JSON and PNG.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_glidepane");

/// A fresh folder with theme.gp and the input kit.
fn folder(tag: &str) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("kit");
    let dir = std::env::temp_dir().join(format!("glidepane-mcp-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("kit")).unwrap();
    std::fs::copy(src.join("theme.gp"), dir.join("theme.gp")).unwrap();
    std::fs::copy(src.join("input.gp"), dir.join("kit/input.gp")).unwrap();
    dir
}

struct Server {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    id: u64,
}

impl Server {
    fn start(dir: &Path) -> Server {
        let mut child = Command::new(BIN)
            .args(["mcp", "--allow-dir"])
            .arg(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Server { child, input, output, id: 0 }
    }

    fn send(&mut self, line: &str) -> Value {
        writeln!(self.input, "{line}").unwrap();
        self.input.flush().unwrap();
        let mut s = String::new();
        self.output.read_line(&mut s).unwrap();
        serde_json::from_str(&s).unwrap_or_else(|e| panic!("{e}: {s}"))
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params}).to_string())
    }

    /// A tool call: (isError, structured result, the whole result).
    fn call(&mut self, name: &str, args: Value) -> (bool, Value, Value) {
        let r = self.request("tools/call", json!({"name": name, "arguments": args}));
        let res = r["result"].clone();
        let text = res["content"][0]["text"].as_str().unwrap_or_default().to_string();
        let v = serde_json::from_str(&text).unwrap_or(Value::String(text));
        (res["isError"] == json!(true), v, res)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

#[test]
fn an_agent_builds_and_checks_a_screen() {
    let dir = folder("session");
    let mut s = Server::start(&dir);
    let init = s.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}),
    );
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "glidepane");
    writeln!(s.input, "{}", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).unwrap();
    let tools = s.request("tools/list", json!({}));
    let names: Vec<&str> =
        tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for t in [
        "load",
        "set",
        "get",
        "pointer",
        "key",
        "frame",
        "screenshot",
        "dump",
        "lint",
        "click",
        "show",
        "theme",
        "strings",
        "image",
    ] {
        assert!(names.contains(&t), "{t} in {names:?}");
    }

    // 1. a first try with a typo: load says where and how to fix it
    let gp = dir.join("panel.gp");
    let first = r##"use "theme.gp"
use "kit/input.gp"
screen Panel {
  size: 320, 160; fill: $bg
  out runs: int = 0
  in speed: float = 0.4
  Buton { at: 16, 16; label: "Start"; kind: "primary"; on click: runs = runs + 1 }
  text "Speed {round(speed * 100)} %" { at: 16, 80; w: 60; color: #2a2f38 }
}
"##;
    std::fs::write(&gp, first).unwrap();
    let (err, v, _) = s.call("load", json!({"path": "panel.gp"}));
    assert!(err);
    let e = &v["errors"][0];
    assert_eq!(e["line"], 7, "{v}");
    assert!(e["message"].as_str().unwrap().contains("Buton"), "{v}");
    assert!(e["hint"].as_str().unwrap_or_default().contains("Button"), "{v}");

    // 2. fixed: it loads; lint finds the narrow, dark label
    std::fs::write(&gp, first.replace("Buton", "Button")).unwrap();
    let (err, v, _) = s.call("load", json!({"path": "panel.gp"}));
    assert!(!err, "{v}");
    assert_eq!(v["size"], json!([320, 160]));
    assert_eq!(v["values"], json!({"runs": 0, "speed": 0.4}));
    let (_, l, _) = s.call("lint", json!({}));
    let rules: Vec<&str> = l["lints"].as_array().unwrap().iter().map(|x| x["rule"].as_str().unwrap()).collect();
    assert_eq!(l["ok"], false);
    assert!(rules.contains(&"text-fit") && rules.contains(&"contrast"), "{l}");

    // 3. fixed again: clean
    std::fs::write(&gp, first.replace("Buton", "Button").replace("w: 60; color: #2a2f38", "color: $dim")).unwrap();
    s.call("load", json!({"path": "panel.gp"}));
    let (_, l, _) = s.call("lint", json!({}));
    assert_eq!(l, json!({"ok": true, "lints": []}));

    // 4. use it: values, clicks, keys, time
    let (_, v, _) = s.call("set", json!({"name": "speed", "value": 0.75}));
    assert_eq!(v["value"], 0.75);
    let (_, d, _) = s.call("dump", json!({}));
    let label = d["elements"].as_array().unwrap().iter().find(|e| e["kind"] == "text").unwrap();
    assert_eq!(label["text"], "Speed 75 %");
    let (_, v, _) = s.call("click", json!({"x": 70, "y": 36}));
    assert_eq!(v["values"]["runs"], 1);
    let (_, v, _) = s.call("key", json!({"key": "Enter"}));
    assert_eq!(v["values"]["runs"], 2, "the click focused the button; Enter clicks it");
    let (_, v, _) = s.call("get", json!({"name": "runs"}));
    assert_eq!(v["value"], 2);
    let (_, v, _) = s.call("pointer", json!({"x": 300, "y": 150, "down": false}));
    assert_eq!(v["events"], json!([]));
    let (_, v, _) = s.call("frame", json!({"advance": 500}));
    assert_eq!(v["now"], 1500.0);
    let (err, _, _) = s.call("frame", json!({"at": 10}));
    assert!(err, "time only moves forward");
    let (_, v, _) = s.call("theme", json!({"name": "light"}));
    assert_eq!(v["theme"], "light");

    // 5. a screenshot: a PNG of the screen's size
    let (err, v, res) = s.call("screenshot", json!({}));
    assert!(!err);
    assert_eq!((v["width"].clone(), v["height"].clone()), (json!(320), json!(160)));
    let img = &res["content"][1];
    assert_eq!(img["mimeType"], "image/png");
    assert!(img["data"].as_str().unwrap().starts_with("iVBORw0KGgo"), "PNG signature");
    assert_eq!(res["structuredContent"]["width"], 320);

    // 6. what is refused
    let (err, v, _) = s.call("load", json!({"path": "../../../../../../etc/passwd"}));
    assert!(err && v.as_str().unwrap().contains("outside the allowed folders"), "{v}");
    std::fs::write(dir.join("notes.txt"), "x").unwrap();
    let (err, v, _) = s.call("load", json!({"path": "notes.txt"}));
    assert!(err && v.as_str().unwrap().contains(".gp files only"), "{v}");
    let (err, v, _) = s.call("load", json!({"path": "https://example.com/a.gp"}));
    assert!(err && v.as_str().unwrap().contains("URLs"), "{v}");
    let (err, v, _) = s.call("set", json!({"name": "nope", "value": 1}));
    assert!(err && v.as_str().unwrap().contains("declares no `nope`"), "{v}");
    let (err, _, _) = s.call("fly", json!({}));
    assert!(err);
    let r = s.request("resources/list", json!({}));
    assert_eq!(r["error"]["code"], -32601);
    let r = s.send("{not json");
    assert_eq!(r["error"]["code"], -32700);
    assert_eq!(s.request("ping", json!({}))["result"], json!({}));
}

#[test]
fn a_use_outside_the_allowed_folder_is_refused() {
    let dir = folder("outside");
    std::fs::write(dir.join("a.gp"), "use \"../../../../../../etc/passwd\"\nscreen A { size: 10, 10 }\n").unwrap();
    let mut s = Server::start(&dir);
    s.request("initialize", json!({"protocolVersion": "2024-11-05"}));
    let (err, v, res) = s.call("load", json!({"path": "a.gp"}));
    assert!(err);
    assert!(v["errors"][0]["message"].as_str().unwrap().contains("outside the allowed folders"), "{v}");
    assert!(res.get("structuredContent").is_none(), "older protocol: text only");
}

#[test]
fn the_command_runs_the_same_tools() {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui");
    let run = |args: &[&str]| {
        let o = Command::new(BIN).args(args).output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).to_string())
    };
    let controls = ui.join("controls.gp");
    let c = controls.to_str().unwrap();
    let (code, out) = run(&["check", c]);
    assert_eq!(code, Some(0), "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["screens"], json!(["Controls", "Fields"]));
    let (code, out) = run(&["dump", c, "--screen", "Fields"]);
    assert_eq!(code, Some(0));
    assert!(out.starts_with("{\"elements\":") || out.contains("\"screen\":\"Fields\""), "{out}");
    let bad = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lint/target_size_bad.gp");
    let (code, out) = run(&["lint", bad.to_str().unwrap()]);
    assert_eq!(code, Some(1));
    assert!(out.contains("target-size"), "{out}");
    let png = std::env::temp_dir().join(format!("glidepane-cli-{}.png", std::process::id()));
    let (code, out) = run(&["render", c, "--png", png.to_str().unwrap(), "--theme", "contrast", "--at", "1500"]);
    assert_eq!(code, Some(0), "{out}");
    let bytes = std::fs::read(&png).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    let (code, _) = run(&["nonsense"]);
    assert_eq!(code, Some(2));
    // wrong use: 2; a failure while doing it: 1
    for args in
        [&[][..], &["check"], &["check", c, "--bogus"], &["check", c, "--at"], &["render", c], &["check", c, "x"]]
    {
        assert_eq!(run(args).0, Some(2), "{args:?}");
    }
    assert_eq!(run(&["check", "/no/such/file.gp"]).0, Some(1));
    let (code, out) = run(&["-V"]);
    assert_eq!((code, out.trim()), (Some(0), format!("glidepane {}", env!("CARGO_PKG_VERSION")).as_str()));
}
