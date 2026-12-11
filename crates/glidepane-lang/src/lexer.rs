//! Tokens of a .gp file. Newlines are tokens (they separate items); `//`
//! comments are skipped.

use crate::error::{Error, Kind, Source, Span};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(String),
    /// `$name`
    Token(String),
    /// Raw string contents (escapes resolved later); span covers the quotes.
    Str,
    Number(f64, Unit),
    /// RGBA
    Color(u32),
    Punct(&'static str),
    Newline,
    Eof,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    None,
    Deg,
    Ms,
    S,
    Percent,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

const PUNCT: [&str; 26] = [
    "==", "!=", "<=", ">=", "&&", "||", "{", "}", "(", ")", "[", "]", ",", ";", ":", ".", "?", "=", "<", ">", "+", "-",
    "*", "/", "%", "!",
];

/// Lexes `src.text[start..end]` (a whole file, or an interpolation inside a string).
pub fn lex(src: &Arc<Source>, start: usize, end: usize) -> Result<Vec<Token>, Error> {
    let text = &src.text;
    let b = text.as_bytes();
    let mut i = start;
    let mut out = Vec::new();
    let err = |s: usize, e: usize, m: &str| Error::new(Kind::Lex, src, Span::new(s, e), m);
    while i < end {
        let c = b[i];
        let s = i;
        match c {
            b' ' | b'\t' | b'\r' => i += 1,
            b'\n' => {
                out.push(Token { tok: Tok::Newline, span: Span::new(i, i + 1) });
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < end && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                i += 1;
                loop {
                    if i >= end || b[i] == b'\n' {
                        return Err(err(s, i, "unterminated string").hint("close it with \" on the same line"));
                    }
                    match b[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                out.push(Token { tok: Tok::Str, span: Span::new(s, i) });
            }
            b'#' => {
                i += 1;
                while i < end && b[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                let hex = &text[s + 1..i];
                let ok = (hex.len() == 6 || hex.len() == 8) && hex.bytes().all(|h| h.is_ascii_hexdigit());
                if !ok {
                    return Err(err(s, i, &format!("bad color `{}`", &text[s..i]))
                        .hint("write #rrggbb or #rrggbbaa with hex digits"));
                }
                let v = u32::from_str_radix(hex, 16).expect("hex");
                let rgba = if hex.len() == 6 { v << 8 | 0xff } else { v };
                out.push(Token { tok: Tok::Color(rgba), span: Span::new(s, i) });
            }
            b'$' => {
                i += 1;
                let n = ident_end(b, i, end);
                if n == i {
                    return Err(err(s, i + 1, "`$` must be followed by a token name").hint("e.g. $accent"));
                }
                out.push(Token { tok: Tok::Token(text[i..n].to_string()), span: Span::new(s, n) });
                i = n;
            }
            b'0'..=b'9' => {
                while i < end && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i + 1 < end && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < end && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let v: f64 = text[s..i].parse().map_err(|_| err(s, i, "bad number"))?;
                if !v.is_finite() || v > 1e15 {
                    return Err(err(s, i, "number too large"));
                }
                let u = ident_end(b, i, end);
                let unit = match &text[i..u] {
                    "" if i < end && b[i] == b'%' => {
                        i += 1;
                        Unit::Percent
                    }
                    "" => Unit::None,
                    "deg" => Unit::Deg,
                    "ms" => Unit::Ms,
                    "s" => Unit::S,
                    other => {
                        return Err(err(i, u, &format!("unknown unit `{other}`"))
                            .hint("units are deg, ms, s and %; lengths have no unit"));
                    }
                };
                if !matches!(unit, Unit::None | Unit::Percent) {
                    i = u;
                }
                out.push(Token { tok: Tok::Number(v, unit), span: Span::new(s, i) });
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let mut n = ident_end(b, i, end);
                // easings are the only hyphenated words
                if &text[s..n] == "ease" {
                    for suffix in ["-in-out", "-out", "-in"] {
                        if text[n..end].starts_with(suffix) && ident_end(b, n + suffix.len(), end) == n + suffix.len() {
                            n += suffix.len();
                            break;
                        }
                    }
                }
                out.push(Token { tok: Tok::Ident(text[s..n].to_string()), span: Span::new(s, n) });
                i = n;
            }
            _ => {
                let rest = &text[i..end];
                if let Some(p) = PUNCT.iter().find(|p| rest.starts_with(**p)) {
                    i += p.len();
                    out.push(Token { tok: Tok::Punct(p), span: Span::new(s, i) });
                } else {
                    let ch = rest.chars().next().unwrap_or('?');
                    let hint = if ch == '\'' { "strings use double quotes" } else { "remove it" };
                    return Err(err(s, s + ch.len_utf8(), &format!("unexpected character `{ch}`")).hint(hint));
                }
            }
        }
    }
    out.push(Token { tok: Tok::Eof, span: Span::new(end, end) });
    Ok(out)
}

fn ident_end(b: &[u8], mut i: usize, end: usize) -> usize {
    while i < end && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
        i += 1;
    }
    i
}
