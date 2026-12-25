//! `glidepane fmt`: one layout for `.gp` files. Only whitespace changes:
//! two spaces per open bracket, no trailing spaces, at most one blank line,
//! none right after a line that opens a block, one newline at the end.
//! The tokens of the result are checked against the input's, so a bug here
//! cannot change what a file means.

use crate::error::{Error, Kind, Source, Span};
use crate::lexer::lex;

/// The formatted text, or the error that keeps the file from being formatted
/// (a file must lex and parse first).
pub fn format_source(name: &str, text: &str) -> Result<String, Error> {
    let src = Source::new(name, text);
    crate::parser::parse_file(&src)?;
    let out = layout(text);
    let after = Source::new(name, &out);
    let same = |a: &std::sync::Arc<Source>| -> Result<Vec<String>, Error> {
        // blank lines go away: compare runs of line ends as one
        let mut v: Vec<String> = Vec::new();
        for k in lex(a, 0, a.text.len())? {
            let t = a.text[k.span.start..k.span.end].to_string();
            if t == "\n" && v.last().is_none_or(|l| l == "\n") {
                continue;
            }
            v.push(t);
        }
        if v.last().is_some_and(|l| l == "\n") {
            v.pop();
        }
        Ok(v)
    };
    if same(&src)? != same(&after)? {
        return Err(Error::new(Kind::Syntax, &src, Span::new(0, 0), "the formatter would change the tokens")
            .hint("please report this file"));
    }
    Ok(out)
}

fn layout(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut blank = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            blank = true;
            continue;
        }
        let (lead, opens, closes) = brackets(line);
        if blank && out.last().is_some_and(|l| !l.ends_with('{') && !l.ends_with('[') && !l.ends_with('(')) {
            out.push(String::new());
        }
        blank = false;
        out.push(format!("{}{line}", "  ".repeat(depth.saturating_sub(lead))));
        depth = (depth.saturating_sub(lead) + opens).saturating_sub(closes);
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// Closing brackets before anything else on the line (they dedent it), then
/// the other opening and closing brackets, outside strings and comments.
fn brackets(line: &str) -> (usize, usize, usize) {
    let (mut lead, mut opens, mut closes) = (0, 0, 0);
    let (mut in_str, mut other) = (false, false);
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if in_str {
            match c {
                b'\\' => i += 1,
                b'"' => in_str = false,
                _ => {}
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            break;
        } else {
            match c {
                b'"' => in_str = true,
                b'{' | b'[' | b'(' => opens += 1,
                b'}' | b']' | b')' if !other => lead += 1,
                b'}' | b']' | b')' => closes += 1,
                _ => {}
            }
            if !matches!(c, b'}' | b']' | b')' | b' ' | b'\t') || other {
                other = true;
            }
        }
        if c == b'"' {
            other = true;
        }
        i += 1;
    }
    (lead, opens, closes)
}

#[cfg(test)]
mod tests {
    use super::format_source;

    #[test]
    fn indents_and_trims() {
        let messy =
            "screen Main {\n\n\n      text { value: \"a {{ b\" }   \n// c {\n   row {\n  box { }\n }\n\n\n\n}\n\n";
        let want = "screen Main {\n  text { value: \"a {{ b\" }\n  // c {\n  row {\n    box { }\n  }\n\n}\n";
        assert_eq!(format_source("t.gp", messy).unwrap(), want);
        assert_eq!(format_source("t.gp", want).unwrap(), want);
    }

    #[test]
    fn refuses_broken_files() {
        assert!(format_source("t.gp", "screen Main {\n").is_err());
    }
}
