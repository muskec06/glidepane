//! Errors with a file position, a caret line and a hint; also as JSON.

use std::fmt;
use std::sync::Arc;

/// Byte range in a source file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end: end.max(start) }
    }
    pub fn to(self, other: Span) -> Span {
        Span::new(self.start.min(other.start), self.end.max(other.end))
    }
}

/// A source file: its name (as given) and its text.
#[derive(Debug)]
pub struct Source {
    pub name: String,
    pub text: String,
}

impl Source {
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Arc<Self> {
        Arc::new(Self { name: name.into(), text: text.into() })
    }

    /// 1-based line and column (in characters) of a byte offset.
    pub fn line_col(&self, at: usize) -> (usize, usize) {
        let at = at.min(self.text.len());
        let before = &self.text[..floor_char(&self.text, at)];
        let line = before.matches('\n').count() + 1;
        let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        (line, col)
    }

    fn line_text(&self, line: usize) -> &str {
        self.text.lines().nth(line - 1).unwrap_or("")
    }
}

fn floor_char(s: &str, mut i: usize) -> usize {
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// What kind of error: stable names, also in the JSON form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Character or token the lexer cannot read.
    Lex,
    /// Valid tokens in an invalid order.
    Syntax,
    /// Unknown element, component, property, function, name or token.
    Unknown,
    /// A name defined twice.
    Duplicate,
    /// A rule of the language: `at` inside a layout, emit of an undeclared
    /// event, assignment to an `in` property, ...
    Rule,
    /// A component uses itself.
    Cycle,
    /// A limit of docs/ui-language-v0.md §9.
    Limit,
    /// A file outside the allowed folders, a URL, or a file that cannot be read.
    File,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Lex => "lex",
            Kind::Syntax => "syntax",
            Kind::Unknown => "unknown",
            Kind::Duplicate => "duplicate",
            Kind::Rule => "rule",
            Kind::Cycle => "cycle",
            Kind::Limit => "limit",
            Kind::File => "file",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Error {
    pub kind: Kind,
    pub source: Option<Arc<Source>>,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

impl Error {
    pub fn new(kind: Kind, source: &Arc<Source>, span: Span, message: impl Into<String>) -> Self {
        Self { kind, source: Some(source.clone()), span, message: message.into(), hint: None }
    }

    /// An error not tied to a position (e.g. a file that cannot be opened).
    pub fn bare(kind: Kind, file: &str, message: impl Into<String>) -> Self {
        Self { kind, source: Some(Source::new(file, "")), span: Span::default(), message: message.into(), hint: None }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn file(&self) -> &str {
        self.source.as_ref().map_or("", |s| &s.name)
    }

    pub fn line_col(&self) -> (usize, usize) {
        self.source.as_ref().map_or((0, 0), |s| s.line_col(self.span.start))
    }

    /// `{"file":..,"line":..,"column":..,"kind":..,"message":..,"hint":..}`
    pub fn to_json(&self) -> String {
        let (line, col) = self.line_col();
        format!(
            "{{\"file\":{},\"line\":{line},\"column\":{col},\"kind\":\"{}\",\"message\":{},\"hint\":{}}}",
            json_str(self.file()),
            self.kind.name(),
            json_str(&self.message),
            self.hint.as_deref().map_or("null".into(), json_str)
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (line, col) = self.line_col();
        write!(f, "{}:{line}:{col}: {}", self.file(), self.message)?;
        if let Some(src) = self.source.as_ref().filter(|s| !s.text.is_empty()) {
            let text = src.line_text(line);
            let (_, end_col) = src.line_col(self.span.end);
            let (end_line, _) = src.line_col(self.span.end);
            let width = if end_line == line { end_col.saturating_sub(col).max(1) } else { 1 };
            write!(f, "\n  {text}\n  {}{}", " ".repeat(col - 1), "^".repeat(width))?;
            if let Some(h) = &self.hint {
                write!(f, " {h}")?;
            }
        } else if let Some(h) = &self.hint {
            write!(f, " ({h})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

/// A JSON string literal.
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// All errors as a JSON array.
pub fn errors_json(errors: &[Error]) -> String {
    format!("[{}]", errors.iter().map(Error::to_json).collect::<Vec<_>>().join(","))
}

/// The closest candidate within edit distance 2 (for "did you mean").
pub fn suggest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    candidates
        .into_iter()
        .map(|c| (distance(word, c), c))
        .filter(|(d, c)| *d <= 2 && *d < c.len().max(word.len()))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}
