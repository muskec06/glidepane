//! phase-1/02: the documentation's examples parse, each error kind is
//! reported with a position and hint, random input never panics, and the
//! loader stays inside its folders and limits.

use glidepane_lang::{Kind, Loader, Source, check_source, errors_json, parse_file, parse_items, schema_json};
use std::path::{Path, PathBuf};

/// `loader` with the kit of crates/glidepane/kit as `@kit/...` (the
/// glidepane crate builds it in; this crate's tests read it from the tree).
fn with_kit(loader: Loader) -> Loader {
    let dir = root().join("crates/glidepane/kit");
    let files: Vec<(String, String)> = ["theme", "input", "display", "overlay"]
        .iter()
        .map(|f| (format!("@kit/{f}.gp"), std::fs::read_to_string(dir.join(format!("{f}.gp"))).unwrap()))
        .collect();
    loader.with_builtin(&files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn doc() -> String {
    std::fs::read_to_string(root().join("docs/ui-language-v0.md")).unwrap()
}

/// The ```gp blocks of the design document.
fn gp_blocks() -> Vec<String> {
    let d = doc();
    let mut out = vec![];
    let mut rest = d.as_str();
    while let Some(i) = rest.find("```gp\n") {
        let after = &rest[i + 6..];
        let end = after.find("```").unwrap();
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

#[test]
fn every_document_example_parses() {
    let blocks = gp_blocks();
    assert!(blocks.len() >= 6, "found {} blocks", blocks.len());
    for (i, b) in blocks.iter().enumerate() {
        let src = Source::new(format!("doc-block-{i}"), b.clone());
        let first = b.split_whitespace().next().unwrap_or("");
        let r = if ["use", "theme", "component", "screen"].contains(&first) {
            parse_file(&src).map(|_| ())
        } else {
            parse_items(&src).map(|_| ())
        };
        if let Err(e) = r {
            panic!("document block {i} does not parse:\n{e}\n---\n{b}");
        }
    }
}

#[test]
fn example_files_match_the_document() {
    let d = doc();
    for name in ["theme.gp", "dashboard.gp"] {
        let marker = format!("`{name}`:\n\n```gp\n");
        let start = d.find(&marker).unwrap() + marker.len();
        let block = &d[start..start + d[start..].find("```").unwrap()];
        let dir = if name == "theme.gp" { "crates/glidepane/kit" } else { "examples/ui" };
        let file = std::fs::read_to_string(root().join(dir).join(name)).unwrap();
        assert_eq!(block, file, "{dir}/{name} differs from docs/ui-language-v0.md §8");
    }
}

#[test]
fn reference_dashboard_loads() {
    let path = root().join("examples/ui/dashboard.gp");
    let loader = with_kit(Loader::for_file(&path).unwrap());
    let p = match loader.load(&path) {
        Ok(p) => p,
        Err(errs) => panic!("{}", errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")),
    };
    assert_eq!(p.files.len(), 2);
    assert_eq!(p.tokens.len(), 24);
    let screen = p.screen("Dashboard").unwrap();
    assert_eq!(screen.children.len(), 8, "status row, line, gauge, 3 tiles, chart, buttons");
    assert!(p.elements > 40 && p.elements < 200, "{} elements", p.elements);
}

fn errors(text: &str) -> Vec<glidepane_lang::Error> {
    match check_source("t.gp", text) {
        Ok(_) => panic!("expected an error for:\n{text}"),
        Err(e) => e,
    }
}

fn one(text: &str, kind: Kind, contains: &str) -> glidepane_lang::Error {
    let errs = errors(text);
    let e = errs.iter().find(|e| e.kind == kind && e.message.contains(contains)).unwrap_or_else(|| {
        panic!(
            "no {kind:?} error containing `{contains}`; got:\n{}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")
        )
    });
    e.clone()
}

const THEME: &str = "theme t { text: #ffffff; dim: #888888 }\n";

#[test]
fn error_kinds() {
    one("screen S { size: 1, 1; fill: 'x' }", Kind::Lex, "unexpected character");
    one("screen S { size: 1, 1\n text \"a }", Kind::Lex, "unterminated string");
    one("screen S { size: 1, 1; fill: #12345 }", Kind::Lex, "bad color");
    one("screen S { size: 16px, 1 }", Kind::Lex, "unknown unit");
    one("screen S { size: 1, 1\n rect { fill: }", Kind::Syntax, "expected a value");
    one("screen S { size: 1, 1\n rect {", Kind::Syntax, "expected `}`");
    one("component tile() rect {}", Kind::Syntax, "upper-case");
    one("screen S { size: 1, 1\n rectangle {} }", Kind::Unknown, "unknown element `rectangle`");
    one("screen S { size: 1, 1\n Tile {} }", Kind::Unknown, "unknown component `Tile`");
    one("screen S { size: 1, 1\n rect { fill: nope } }", Kind::Unknown, "unknown name `nope`");
    one("screen S { size: 1, 1\n rect { fill: $nope } }", Kind::Unknown, "unknown theme token");
    one("screen S { size: 1, 1\n path { d: arcc(1, 2, 3, 0deg, 9deg) } }", Kind::Unknown, "unknown function");
    one("screen S { size: 1, 1\n path { d: arc(1, 2) } }", Kind::Rule, "takes 5 arguments");
    one("screen S { size: 1, 1\n in a: float\n in a: float }", Kind::Duplicate, "declared twice");
    one("screen S { size: 1, 1\n row { rect { at: 1, 2 } } }", Kind::Rule, "`at` inside a row");
    one("screen S { size: 1, 1\n rect { on click: emit go } }", Kind::Unknown, "unknown event `go`");
    one("screen S { size: 1, 1\n in a: float\n rect { on click: a = 1 } }", Kind::Rule, "set by the app");
    one("screen S { size: 1, 1\n text \"a\" { rect {} } }", Kind::Rule, "has no children");
    one("screen S { size: 1, 1\n repeat i in 3 { fill: #000000 } }", Kind::Rule, "elements only");
    one("screen S { }", Kind::Rule, "has no `size`");
    one("component A() rect { B {} }\ncomponent B() rect { A {} }", Kind::Cycle, "uses itself");
    one("screen S { size: 1, 1\n repeat i in 20000 { rect {} } }", Kind::Limit, "repeat count");
    one(&format!("screen S {{ size: 1, 1\n{}{} }}", "group {".repeat(70), "}".repeat(70)), Kind::Limit, "nesting");
    // long operator and postfix chains nest as deep as they are long (a stack overflow before)
    let chain = vec!["1"; 20000].join("+");
    one(&format!("screen S {{ size: 1, 1\n rect {{ w: {chain} }} }}"), Kind::Limit, "nesting");
    one(&format!("screen S {{ size: 1, 1\n rect {{ w: x{} }} }}", ".a".repeat(20000)), Kind::Limit, "nesting");
    one(&format!("screen S {{ size: 1, 1\n rect {{ w: x{} }} }}", "[0]".repeat(20000)), Kind::Limit, "nesting");
    assert!(
        check_source("t.gp", &format!("screen S {{ size: 1, 1\n rect {{ w: {} }} }}", vec!["1"; 40].join("+"))).is_ok()
    );
    one(
        "screen S { size: 1, 1\n repeat i in 9000 { repeat j in 9 { rect {} } } }",
        Kind::Limit,
        "more than 20000 elements",
    );
    one("theme a { x: 1 }\ntheme b { y: 1 }\nscreen S { size: 1, 1 }", Kind::Rule, "different tokens");
    one("use \"t.gp\"\nscreen S { size: 1, 1 }", Kind::File, "needs files");
}

#[test]
fn error_text_and_json_carry_position_and_hint() {
    let e =
        one(&format!("{THEME}screen S {{ size: 1, 1\n  text \"RPM\" {{ colour: $dim }}\n}}"), Kind::Unknown, "colour");
    let shown = e.to_string();
    assert!(shown.starts_with("t.gp:3:16: unknown property `colour` on `text`"), "{shown}");
    assert!(
        shown.contains("  text \"RPM\" { colour: $dim }\n                 ^^^^^^ did you mean `color`?"),
        "{shown}"
    );
    let json = errors_json(&[e]);
    assert!(json.contains("\"line\":3,\"column\":16,\"kind\":\"unknown\""), "{json}");
    assert!(json.contains("\"hint\":\"did you mean `color`?\""), "{json}");
}

#[test]
fn schema_lists_what_the_parser_accepts() {
    let s = schema_json();
    for e in glidepane_lang::parser::ELEMENTS {
        assert!(s.contains(&format!("{{\"name\":\"{e}\"")), "schema lacks {e}");
    }
    // balanced JSON brackets outside strings
    let (mut depth, mut in_str, mut esc) = (0i32, false, false);
    for c in s.chars() {
        match (in_str, esc, c) {
            (true, true, _) => esc = false,
            (true, false, '\\') => esc = true,
            (true, false, '"') | (false, _, '"') => in_str = !in_str,
            (false, _, '{' | '[') => depth += 1,
            (false, _, '}' | ']') => depth -= 1,
            _ => {}
        }
        assert!(depth >= 0);
    }
    assert_eq!(depth, 0);
}

/// xorshift: deterministic pseudo-random input.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn random_input_never_panics() {
    let base = std::fs::read_to_string(root().join("examples/ui/dashboard.gp")).unwrap().into_bytes();
    let alphabet = b"{}()[]:;,.$#\"\\ \n\t-+*/%<>=!&|?abcxyz019_textrectrepeat";
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for round in 0..3000 {
        let bytes: Vec<u8> = if round % 2 == 0 {
            (0..rng.next() % 200).map(|_| alphabet[(rng.next() % alphabet.len() as u64) as usize]).collect()
        } else {
            let mut b = base.clone();
            for _ in 0..1 + rng.next() % 6 {
                let i = (rng.next() % b.len() as u64) as usize;
                match rng.next() % 3 {
                    0 => b[i] = alphabet[(rng.next() % alphabet.len() as u64) as usize],
                    1 => {
                        b.remove(i);
                    }
                    _ => b.insert(i, alphabet[(rng.next() % alphabet.len() as u64) as usize]),
                }
            }
            b
        };
        let text = String::from_utf8_lossy(&bytes).replace("use \"theme.gp\"", "");
        let _ = check_source("fuzz.gp", &text);
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("glidepane-lang-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("app")).unwrap();
    d
}

#[test]
fn loader_stays_inside_allowed_folders() {
    let d = temp_dir("files");
    std::fs::write(d.join("secret.gp"), "theme x { a: 1 }").unwrap();
    std::fs::write(d.join("app/a.gp"), "use \"../secret.gp\"\nscreen S { size: 1, 1 }").unwrap();
    std::fs::write(d.join("app/b.gp"), "use \"https://example.com/x.gp\"\nscreen S { size: 1, 1 }").unwrap();
    std::fs::write(d.join("app/c.gp"), "screen S { size: 1, 1\n image \"../logo.png\" }").unwrap();
    std::fs::write(d.join("app/d.gp"), "use \"missing.gp\"\nscreen S { size: 1, 1 }").unwrap();
    std::fs::write(d.join("logo.png"), [0u8]).unwrap();
    let loader = Loader::for_file(&d.join("app/a.gp")).unwrap();
    for (file, msg) in [
        ("a.gp", "outside the allowed folders"),
        ("b.gp", "URLs are not allowed"),
        ("c.gp", "outside the allowed folders"),
        ("d.gp", "cannot open"),
    ] {
        let errs = loader.load(&d.join("app").join(file)).err().unwrap_or_else(|| panic!("{file} loaded"));
        assert!(errs.iter().any(|e| e.kind == Kind::File && e.message.contains(msg)), "{file}: {errs:?}");
    }
    // the same folder is allowed explicitly
    let wide = Loader::new(&[&d]).unwrap();
    assert!(wide.load(&d.join("app/a.gp")).is_ok());
    // size limit
    std::fs::write(d.join("app/big.gp"), " ".repeat(2 << 20)).unwrap();
    let errs = loader.load(&d.join("app/big.gp")).err().unwrap();
    assert_eq!(errs[0].kind, Kind::Limit);
    let _ = std::fs::remove_dir_all(&d);
}

/// Every file in examples/ui checks clean (motion.gp uses `!`, phase-1/06a).
#[test]
fn every_example_file_checks() {
    for entry in std::fs::read_dir(root().join("examples/ui")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "gp") {
            let loader = with_kit(Loader::for_file(&path).unwrap());
            if let Err(errs) = loader.load(&path) {
                panic!("{}", errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
            }
        }
    }
    assert!(check_source("t.gp", "screen S { size: 10, 10\n in on: bool\n if !on { rect { } } }").is_ok());
}

/// phase-2/02a: component events, `emit name(value)`, `event`, `on drag`, `input`.
#[test]
fn component_events_and_event_values() {
    let ok = "component T(on: bool) rect { event change\n on click: emit change(!on)\n input: true }\n\
              screen S { size: 1, 1\n out o: bool = false\n out x: float = 0\n\
              T { on: o; on change: o = event.value }\n rect { on drag: x = event.x } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one(
        "component T() rect { event change }\nscreen S { size: 1, 1\n T { on chnage: emit x } }",
        Kind::Unknown,
        "chnage",
    );
    one("screen S { size: 1, 1\n rect { fill: event.x } }", Kind::Unknown, "unknown name `event`");
    one("component T() rect { event change\n on click: emit change(1 }", Kind::Syntax, "`)`");
}

#[test]
fn focus_and_keys() {
    let ok = "screen S { size: 1, 1\n out k: string = \"\"\n\
              rect { focusable: true; border: (focused ? 2 : 1) #ffffff\n on key: k = event.key\n on focus: k = \"in\"\n on blur: k = \"out\" } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one("screen S { size: 1, 1\n rect { focusable: true\n on kye: emit x } }", Kind::Unknown, "kye");
}

#[test]
fn field_element() {
    let ok = "screen S { size: 1, 1\n out t: string = \"\"\n\
              field t { placeholder: \"Name\"\n on change: t = event.value\n on submit: t = \"\" } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one("screen S { size: 1, 1\n field { } }", Kind::Rule, "needs its text");
    one("screen S { size: 1, 1\n field \"x\" { rect { } } }", Kind::Rule, "no children");
    one("screen S { size: 1, 1\n rect { on submit: emit x } }", Kind::Unknown, "submit");
}

#[test]
fn repeat_index_list_index_delay_loop() {
    let ok = "screen S { size: 1, 1\n in names: list<string> = [\"a\", \"b\"]\n out sel: int = 0\n\
              column { repeat n, i in names { text n { color: i == sel ? #ffffffff : #888888ff\n\
              enter: fade 200ms delay i * 40ms\n animate color: 120ms ease-out delay 30ms } } }\n\
              text names[sel] { at: loop(1200ms) * 100, 0 } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one("screen S { size: 1, 1\n repeat a, b in 3 { text c { } } }", Kind::Unknown, "`c`");
    one("screen S { size: 1, 1\n text [1][0 { } }", Kind::Syntax, "`]`");
}

#[test]
fn overlay_layer_outside_root_find() {
    let ok = "screen S { size: 1, 1\n out open: bool = false\n in opts: list<string> = [\"a\"]\n\
              group { on outside: open = false\n if open { rect { layer: overlay; at: -parent.x, -parent.y; size: root.w, root.h\n\
              text \"{find(opts, opts[0])}\" { } } } } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one("screen S { size: 1, 1\n rect { on outsde: emit x } }", Kind::Unknown, "outsde");
}

#[test]
fn scroll_element() {
    let ok = "screen S { size: 1, 1\n out off: float = 0\n\
              scroll { size: 10, 10; axis: horizontal; thumb: false\n on change: off = event.value + event.max\n column { } } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one("screen S { size: 1, 1\n scroll { axes: vertical } }", Kind::Unknown, "axes");
}

#[test]
fn theme_tokens_as_durations() {
    let ok = "theme a { fast: 120ms; radius: 8 }\ntheme b { fast: 0ms; radius: 2 }\n\
              screen S { size: 1, 1\n rect { radius: $radius; fill: #ffffff\n animate fill: $fast ease-out\n enter: fade $fast } }";
    if let Err(e) = check_source("t.gp", ok) {
        panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"));
    }
    one(
        "theme a { fast: 120ms }\nscreen S { size: 1, 1\n rect { fill: #ffffff\n animate fill: $slow } }",
        Kind::Unknown,
        "slow",
    );
    one("screen S { size: 1, 1\n rect { fill: #ffffff\n animate fill: 3 } }", Kind::Rule, "needs a duration");
}
