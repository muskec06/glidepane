//! Translations: `strings` tables, `$key` in text, switching at run time
//! (MCP tool, load argument, stdin line) and the checks on the tables.

use glidepane::session::Session;
use glidepane_lang::check_source;
use serde_json::json;

const APP: &str = r#"strings en {
  title: "Pump"
  greeting: "Hello"
}

strings tr {
  title: "Pompa"
  greeting: "Merhaba"
}

screen Main {
  size: 300, 100
  in name: string = "Ada"
  text $title { at: 10, 10 }
  text "{$greeting}, {name}!" { at: 10, 40 }
}
"#;

fn texts(s: &mut Session) -> String {
    s.call("dump", &json!({})).unwrap().json.to_string()
}

#[test]
fn tables_switch_text() {
    let d = std::env::temp_dir().join(format!("gp-strings-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let d = d.canonicalize().unwrap();
    std::fs::write(d.join("app.gp"), APP).unwrap();
    let mut s = Session::new(std::slice::from_ref(&d)).unwrap();
    let l = s.call("load", &json!({"path": d.join("app.gp").to_string_lossy()})).unwrap().json;
    assert_eq!(l["strings_tables"], json!(["en", "tr"]));
    assert_eq!(l["strings"], json!("en"));
    let t = texts(&mut s);
    assert!(t.contains("Pump") && t.contains("Hello, Ada!"), "{t}");

    s.call("strings", &json!({"name": "tr"})).unwrap();
    let t = texts(&mut s);
    assert!(t.contains("Pompa") && t.contains("Merhaba, Ada!") && !t.contains("Hello"), "{t}");
    let e = s.call("strings", &json!({"name": "de"})).err().unwrap();
    assert!(e.contains("no strings `de`; the files have: en, tr"), "{e}");

    // the load argument, and a stdin control line
    let l = s.call("load", &json!({"path": d.join("app.gp").to_string_lossy(), "strings": "tr"})).unwrap().json;
    assert_eq!(l["strings"], json!("tr"));
    let fonts = glidepane::demo::shared_fonts().unwrap();
    let mut ui = glidepane::ui::Ui::load(&d.join("app.gp"), None, fonts).unwrap();
    glidepane::control::apply(&mut ui, r#"{"strings": "tr"}"#, std::slice::from_ref(&d)).unwrap();
    assert_eq!(ui.strings(), Some("tr"));
    assert!(glidepane::control::apply(&mut ui, r#"{"strings": 3}"#, &[]).is_err());
}

#[test]
fn tables_are_checked() {
    let err = |src: &str| match check_source("t.gp", src) {
        Ok(_) => panic!("no error for:\n{src}"),
        Err(e) => e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    };
    let screen = "screen A {\n  size: 10, 10\n  text $hi { }\n}\n";
    // every table has the same keys
    let e =
        err(&format!("strings en {{\n  hi: \"Hi\"\n  bye: \"Bye\"\n}}\nstrings tr {{\n  hi: \"Selam\"\n}}\n{screen}"));
    assert!(e.contains("strings `tr` and strings `en` define different keys") && e.contains("bye"), "{e}");
    // a value is one plain text
    let e = err(&format!("strings en {{\n  hi: 3\n}}\n{screen}"));
    assert!(e.contains("a strings value is one text in quotes"), "{e}");
    let e = err(&format!("strings en {{\n  hi: \"{{x}}\"\n}}\n{screen}"));
    assert!(e.contains("a strings value is one text in quotes"), "{e}");
    // a key is not also a theme token, and a key is defined once
    let e = err(&format!("theme d {{\n  hi: #ffffff\n}}\nstrings en {{\n  hi: \"Hi\"\n}}\n{screen}"));
    assert!(e.contains("`$hi` is a theme token and a strings key"), "{e}");
    let e = err(&format!("strings en {{\n  hi: \"Hi\"\n  hi: \"Ho\"\n}}\n{screen}"));
    assert!(e.contains("key `hi` defined twice"), "{e}");
    // an unknown key is the usual unknown-token error
    assert!(err("strings en {\n  hello: \"Hi\"\n}\nscreen A {\n  size: 10, 10\n  text $hi { }\n}\n").contains("hi"));
    assert!(check_source("t.gp", &format!("strings en {{\n  hi: \"Hi\"\n}}\n{screen}")).is_ok());
}
