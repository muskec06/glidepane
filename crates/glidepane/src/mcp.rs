//! `glidepane mcp`: a Model Context Protocol server on stdin/stdout
//! (newline-delimited JSON-RPC 2.0, phase-2/07). One session, one thread:
//! each request is answered before the next is read. The tools are those of
//! [`crate::session::Session`].

use crate::session::{Session, base64};
use serde_json::{Value, json};
use std::io::{BufRead, Read, Write};

/// Protocol versions this server speaks.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Glidepane draws user interfaces written in its .gp language, \
headless. Write or edit a .gp file inside an allowed folder, `load` it (errors come back with \
file:line:col and a hint), then check it without looking: `lint` (text that does not fit, \
contrast, small targets, off-screen elements, unused declarations) and `dump` (every element's \
box, text and resolved values). Drive it like a user with `click`, `pointer` and `key`, set its \
`in` values with `set`, read values with `get`, and move time with `frame` (motions run on that \
clock). `screenshot` returns a PNG. Files outside the allowed folders are never read and \
nothing is fetched from the network.";

fn reply(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tool_result(session: &mut Session, name: &str, args: &Value, structured: bool) -> Value {
    match session.call(name, args) {
        Ok(out) => {
            let mut content = vec![json!({"type": "text", "text": out.json.to_string()})];
            if let Some(png) = &out.png {
                content.push(json!({"type": "image", "data": base64(png), "mimeType": "image/png"}));
            }
            let mut r = json!({"content": content, "isError": out.error});
            if structured && out.json.is_object() {
                r["structuredContent"] = out.json;
            }
            r
        }
        Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
    }
}

/// Answers one request (None for a notification).
fn handle(session: &mut Session, version: &mut String, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned()?;
    let params = &req["params"];
    Some(match req["method"].as_str().unwrap_or_default() {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            *version = VERSIONS.iter().find(|v| **v == asked).copied().unwrap_or(VERSIONS[0]).to_string();
            reply(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "glidepane", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": INSTRUCTIONS,
                }),
            )
        }
        "ping" => reply(id, json!({})),
        "tools/list" => reply(id, json!({"tools": Session::tools()})),
        "tools/call" => {
            let Some(name) = params["name"].as_str() else {
                return Some(error(id, -32602, "tools/call needs `name`"));
            };
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let structured = version.as_str() >= "2025-06-18";
            reply(id, tool_result(session, name, &args, structured))
        }
        other => error(id, -32601, &format!("method not found: {other}")),
    })
}

/// Longest request line read (a screenshot reply is larger, a request is not).
const MAX_LINE: usize = 8 << 20;

/// Serves requests from `input` until it ends. A line that is too long, not
/// UTF-8 or not JSON gets an error reply; the server goes on.
pub fn serve(mut session: Session, mut input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    let mut version = VERSIONS[0].to_string();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let n = (&mut input).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)?;
        if n == 0 {
            return Ok(());
        }
        let answer = if buf.len() > MAX_LINE && buf.last() != Some(&b'\n') {
            // skip the rest of the line
            loop {
                let used = {
                    let rest = input.fill_buf()?;
                    if rest.is_empty() {
                        break;
                    }
                    match rest.iter().position(|&b| b == b'\n') {
                        Some(i) => {
                            input.consume(i + 1);
                            break;
                        }
                        None => rest.len(),
                    }
                };
                input.consume(used);
            }
            Some(error(Value::Null, -32700, &format!("request longer than {MAX_LINE} bytes")))
        } else {
            match std::str::from_utf8(&buf) {
                Err(_) => Some(error(Value::Null, -32700, "request is not UTF-8")),
                Ok(line) if line.trim().is_empty() => None,
                Ok(line) => match serde_json::from_str::<Value>(line) {
                    Ok(req) => {
                        let run = std::panic::AssertUnwindSafe(|| handle(&mut session, &mut version, &req));
                        match std::panic::catch_unwind(run) {
                            Ok(a) => a,
                            Err(_) => Some(error(req["id"].clone(), -32603, "internal error (a bug in glidepane)")),
                        }
                    }
                    Err(e) => Some(error(Value::Null, -32700, &format!("parse error: {e}"))),
                },
            }
        };
        if let Some(a) = answer {
            writeln!(output, "{a}")?;
            output.flush()?;
        }
    }
}
