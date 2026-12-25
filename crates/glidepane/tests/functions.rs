//! List aggregates: min, max, sum and avg of one list.

use glidepane::session::Session;
use serde_json::json;

#[test]
fn aggregates_of_a_list() {
    let d = std::env::temp_dir().join(format!("gp-fn-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let d = d.canonicalize().unwrap();
    std::fs::write(
        d.join("f.gp"),
        "screen A {\n  size: 200, 100\n  in xs: list<float> = [3, 1.5, 2]\n  \
         text \"{min(xs)}|{max(xs)}|{sum(xs)}|{avg(xs):.2}|{min(4, 2)}|{max(7)}\" { }\n}\n",
    )
    .unwrap();
    let mut s = Session::new(std::slice::from_ref(&d)).unwrap();
    let l = s.call("load", &json!({"path": d.join("f.gp").to_string_lossy()})).unwrap();
    assert!(!l.error, "{}", l.json);
    let text = |s: &mut Session| s.call("dump", &json!({})).unwrap().json.to_string();
    assert!(text(&mut s).contains("1.5|3|6.5|2.17|2|7"), "{}", text(&mut s));
    s.call("set", &json!({"name": "xs", "value": []})).unwrap();
    assert!(text(&mut s).contains("0|0|0|0.00|2|7"), "{}", text(&mut s));
}
