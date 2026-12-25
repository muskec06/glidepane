//! Recursive-descent parser for docs/ui-language-v0.md §11. Stops at the
//! first syntax error (checks in check.rs collect all their errors).

use crate::ast::*;
use crate::error::{Error, Kind, Source, Span};
use crate::lexer::{Tok, Token, Unit, lex};
use std::sync::Arc;

/// Nesting limit for blocks and expressions (§9).
pub const MAX_DEPTH: usize = 64;
/// Longest string literal in bytes (§9).
pub const MAX_STRING: usize = 64 * 1024;

pub const ELEMENTS: [&str; 10] = ["group", "rect", "text", "field", "path", "image", "row", "column", "grid", "scroll"];

struct Parser<'a> {
    src: &'a Arc<Source>,
    toks: Vec<Token>,
    pos: usize,
    parens: usize,
    depth: usize,
}

/// Parses a whole file.
pub fn parse_file(src: &Arc<Source>) -> Result<File, Error> {
    let mut p = Parser::new(src, 0, src.text.len())?;
    p.file()
}

/// Parses the items of a block without braces (snippets in documentation, tests).
pub fn parse_items(src: &Arc<Source>) -> Result<Block, Error> {
    let mut p = Parser::new(src, 0, src.text.len())?;
    let items = p.items(true)?;
    Ok(Block { items, span: Span::new(0, src.text.len()) })
}

impl<'a> Parser<'a> {
    fn new(src: &'a Arc<Source>, start: usize, end: usize) -> Result<Self, Error> {
        Ok(Self { src, toks: lex(src, start, end)?, pos: 0, parens: 0, depth: 0 })
    }

    // ---- token helpers ------------------------------------------------

    fn skip_nl_in_parens(&mut self) {
        if self.parens > 0 {
            while self.toks[self.pos].tok == Tok::Newline {
                self.pos += 1;
            }
        }
    }

    fn peek(&mut self) -> &Token {
        self.skip_nl_in_parens();
        &self.toks[self.pos]
    }

    fn peek_at(&mut self, n: usize) -> &Tok {
        self.skip_nl_in_parens();
        &self.toks[(self.pos + n).min(self.toks.len() - 1)].tok
    }

    fn next(&mut self) -> Token {
        self.skip_nl_in_parens();
        let t = self.toks[self.pos].clone();
        if t.tok != Tok::Eof {
            self.pos += 1;
        }
        t
    }

    fn is_punct(&mut self, p: &str) -> bool {
        matches!(&self.peek().tok, Tok::Punct(q) if *q == p)
    }

    fn is_ident(&mut self, word: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(w) if w == word)
    }

    fn eat_punct(&mut self, p: &str) -> bool {
        if self.is_punct(p) {
            self.next();
            true
        } else {
            false
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek().tok, Tok::Newline) || self.is_punct(";") {
            self.next();
        }
    }

    fn describe(t: &Tok) -> String {
        match t {
            Tok::Ident(w) => format!("`{w}`"),
            Tok::Token(w) => format!("`${w}`"),
            Tok::Str => "a string".into(),
            Tok::Number(..) => "a number".into(),
            Tok::Color(_) => "a color".into(),
            Tok::Punct(p) => format!("`{p}`"),
            Tok::Newline => "end of line".into(),
            Tok::Eof => "end of file".into(),
        }
    }

    fn error(&mut self, expected: &str) -> Error {
        let t = self.peek().clone();
        Error::new(Kind::Syntax, self.src, t.span, format!("expected {expected}, found {}", Self::describe(&t.tok)))
    }

    fn expect_punct(&mut self, p: &str) -> Result<Span, Error> {
        if self.is_punct(p) {
            Ok(self.next().span)
        } else {
            let mut e = self.error(&format!("`{p}`"));
            if p == "}" && self.peek().tok == Tok::Eof {
                e = e.hint("a block is not closed");
            } else if p == ":" {
                e = e.hint("properties are written `name: value`");
            }
            Err(e)
        }
    }

    fn name(&mut self, what: &str) -> Result<Name, Error> {
        match self.peek().tok.clone() {
            Tok::Ident(w) => {
                let span = self.next().span;
                Ok(Name { text: w, span })
            }
            _ => Err(self.error(what)),
        }
    }

    fn end_of_item(&mut self) -> Result<(), Error> {
        match self.peek().tok {
            Tok::Newline | Tok::Eof => Ok(()),
            Tok::Punct(";") | Tok::Punct("}") => Ok(()),
            _ => Err(self.error("end of line or `;`").hint("put each item on its own line or separate items with `;`")),
        }
    }

    fn enter(&mut self, span: Span) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::new(Kind::Limit, self.src, span, format!("nesting deeper than {MAX_DEPTH}"))
                .hint("split the screen into components"));
        }
        Ok(())
    }

    // ---- file ---------------------------------------------------------

    fn file(&mut self) -> Result<File, Error> {
        let mut f = File {
            source: self.src.clone(),
            uses: vec![],
            themes: vec![],
            strings: vec![],
            components: vec![],
            screens: vec![],
        };
        loop {
            self.skip_newlines();
            let t = self.peek().clone();
            match &t.tok {
                Tok::Eof => return Ok(f),
                Tok::Ident(w) if w == "use" => {
                    self.next();
                    let s = self.next();
                    if s.tok != Tok::Str {
                        return Err(Error::new(Kind::Syntax, self.src, s.span, "expected a file path in quotes")
                            .hint("use \"theme.gp\""));
                    }
                    if !(f.themes.is_empty() && f.strings.is_empty() && f.components.is_empty() && f.screens.is_empty())
                    {
                        return Err(Error::new(Kind::Syntax, self.src, t.span, "`use` must come before declarations"));
                    }
                    let e = self.string(s.span)?;
                    let path = e.plain_str().ok_or_else(|| {
                        Error::new(Kind::Syntax, self.src, s.span, "a `use` path cannot contain `{...}`")
                    })?;
                    f.uses.push(Use { path: path.to_string(), span: s.span });
                }
                Tok::Ident(w) if w == "theme" || w == "strings" => {
                    let table = w == "strings";
                    self.next();
                    let name = self.name(if table { "a strings table name (e.g. `en`)" } else { "a theme name" })?;
                    let open = self.expect_punct("{")?;
                    let mut tokens = vec![];
                    loop {
                        self.skip_newlines();
                        if self.eat_punct("}") {
                            break;
                        }
                        if self.peek().tok == Tok::Eof {
                            return Err(self.error("`}`").hint("a block is not closed"));
                        }
                        let n = self.name("a token name")?;
                        self.expect_punct(":")?;
                        let at = self.peek().span;
                        let values = self.values()?;
                        if table && !(values.len() == 1 && values[0].plain_str().is_some()) {
                            return Err(Error::new(
                                Kind::Syntax,
                                self.src,
                                at,
                                "a strings value is one text in quotes",
                            )
                            .hint("e.g. greeting: \"Merhaba\"; put values in with \"{$greeting} {name}\""));
                        }
                        tokens.push(Property { name: n, values });
                        self.end_of_item()?;
                    }
                    let _ = open;
                    if table {
                        f.strings.push(Theme { name, tokens });
                    } else {
                        f.themes.push(Theme { name, tokens });
                    }
                }
                Tok::Ident(w) if w == "component" => {
                    self.next();
                    let name = self.name("a component name")?;
                    if !name.text.starts_with(|c: char| c.is_ascii_uppercase()) {
                        return Err(Error::new(Kind::Syntax, self.src, name.span, "component names start upper-case")
                            .hint(format!("e.g. `{}`", capitalize(&name.text))));
                    }
                    self.expect_punct("(")?;
                    self.parens += 1;
                    let mut params = vec![];
                    while !self.is_punct(")") {
                        let pn = self.name("a parameter name")?;
                        self.expect_punct(":")?;
                        let ty = self.ty()?;
                        let default = if self.eat_punct("=") { Some(self.expr()?) } else { None };
                        params.push(Param { name: pn, ty, default });
                        if !self.eat_punct(",") {
                            break;
                        }
                    }
                    self.parens -= 1;
                    self.expect_punct(")")?;
                    let base = self.name("the base element (e.g. `rect`)")?;
                    if !ELEMENTS.contains(&base.text.as_str()) {
                        return Err(Error::new(
                            Kind::Unknown,
                            self.src,
                            base.span,
                            format!("unknown base element `{}`", base.text),
                        )
                        .hint(format!("one of: {}", ELEMENTS.join(", "))));
                    }
                    let body = self.block()?;
                    f.components.push(Component { name, params, base, body });
                }
                Tok::Ident(w) if w == "screen" => {
                    self.next();
                    let name = self.name("a screen name")?;
                    let body = self.block()?;
                    f.screens.push(Screen { name, body });
                }
                _ => {
                    return Err(self.error("`use`, `theme`, `component` or `screen`"));
                }
            }
            self.end_of_item()?;
        }
    }

    fn ty(&mut self) -> Result<Type, Error> {
        let n = self.name("a type")?;
        Ok(match n.text.as_str() {
            "float" => Type::Float,
            "int" => Type::Int,
            "bool" => Type::Bool,
            "string" => Type::String,
            "color" => Type::Color,
            "brush" => Type::Brush,
            "angle" => Type::Angle,
            "duration" => Type::Duration,
            "path" => Type::Path,
            "list" => {
                self.expect_punct("<")?;
                let t = self.ty()?;
                self.expect_punct(">")?;
                Type::List(Box::new(t))
            }
            other => {
                let types = ["float", "int", "bool", "string", "color", "brush", "angle", "duration", "path", "list"];
                let mut e = Error::new(Kind::Unknown, self.src, n.span, format!("unknown type `{other}`"));
                e = e.hint(match crate::error::suggest(other, types) {
                    Some(s) => format!("did you mean `{s}`?"),
                    None => format!("one of: {}", types.join(", ")),
                });
                return Err(e);
            }
        })
    }

    // ---- blocks and items ---------------------------------------------

    fn block(&mut self) -> Result<Block, Error> {
        let open = self.expect_punct("{")?;
        self.enter(open)?;
        let items = self.items(false)?;
        let close = self.expect_punct("}")?;
        self.depth -= 1;
        Ok(Block { items, span: open.to(close) })
    }

    fn items(&mut self, top: bool) -> Result<Vec<Item>, Error> {
        let mut items = vec![];
        loop {
            self.skip_newlines();
            if self.is_punct("}") && !top {
                return Ok(items);
            }
            if self.peek().tok == Tok::Eof {
                if top {
                    return Ok(items);
                }
                return Err(self.error("`}`").hint("a block is not closed"));
            }
            items.push(self.item()?);
            self.end_of_item()?;
        }
    }

    fn item(&mut self) -> Result<Item, Error> {
        let t = self.peek().clone();
        let Tok::Ident(word) = &t.tok else {
            return Err(self.error("a property, a declaration or an element"));
        };
        let colon_next = matches!(self.peek_at(1), Tok::Punct(":"));
        if colon_next {
            let name = self.name("a property name")?;
            self.next();
            let values = self.values()?;
            return Ok(Item::Property(Property { name, values }));
        }
        match word.as_str() {
            "in" | "out" | "prop" => {
                let kind = match word.as_str() {
                    "in" => DeclKind::In,
                    "out" => DeclKind::Out,
                    _ => DeclKind::Prop,
                };
                self.next();
                let name = self.name("a property name")?;
                self.expect_punct(":")?;
                let ty = self.ty()?;
                let default = if self.eat_punct("=") { Some(self.expr()?) } else { None };
                Ok(Item::Decl { kind, name, ty, default })
            }
            "event" => {
                self.next();
                let mut names = vec![self.name("an event name")?];
                while self.eat_punct(",") {
                    names.push(self.name("an event name")?);
                }
                Ok(Item::Events(names))
            }
            "animate" => {
                self.next();
                let prop = self.name("the property to animate")?;
                self.expect_punct(":")?;
                Ok(Item::Animate { prop, timing: self.timing()? })
            }
            "on" => {
                self.next();
                let event = self.name("an event (click, press, release, hover, leave)")?;
                self.expect_punct(":")?;
                let body = if self.eat_punct("{") {
                    let mut body = vec![];
                    loop {
                        self.skip_newlines();
                        if self.eat_punct("}") {
                            break;
                        }
                        if self.peek().tok == Tok::Eof {
                            return Err(self.error("`}`").hint("a block is not closed"));
                        }
                        body.push(self.stmt()?);
                    }
                    body
                } else {
                    vec![self.stmt()?]
                };
                Ok(Item::Handler { event, body })
            }
            "repeat" => {
                let start = self.next().span;
                let var = self.name("a loop variable")?;
                let index = if self.is_punct(",") {
                    self.next();
                    Some(self.name("an index variable")?)
                } else {
                    None
                };
                if !self.is_ident("in") {
                    return Err(self.error("`in`").hint("repeat i in 3 { ... } or repeat item in list { ... }"));
                }
                self.next();
                let over = self.expr()?;
                let block = self.block()?;
                Ok(Item::Child(Child::Repeat { var, index, over, span: start.to(block.span), block }))
            }
            "if" => {
                let start = self.next().span;
                let cond = self.expr()?;
                let block = self.block()?;
                Ok(Item::Child(Child::If { cond, span: start.to(block.span), block }))
            }
            w if w.starts_with(|c: char| c.is_ascii_uppercase()) => {
                let name = self.name("a component")?;
                let block = if self.is_punct("{") { self.block()? } else { Block::default() };
                Ok(Item::Child(Child::Instance { name, block }))
            }
            _ => {
                let name = self.name("an element")?;
                let arg = if self.is_punct("{")
                    || matches!(self.peek().tok, Tok::Newline | Tok::Eof)
                    || self.is_punct(";")
                    || self.is_punct("}")
                {
                    None
                } else {
                    Some(self.expr()?)
                };
                let block = if self.is_punct("{") { self.block()? } else { Block::default() };
                Ok(Item::Child(Child::Element { name, arg, block }))
            }
        }
    }

    fn stmt(&mut self) -> Result<Stmt, Error> {
        if self.is_ident("emit") {
            self.next();
            let name = self.name("an event name")?;
            let value = if self.eat_punct("(") {
                let e = self.expr()?;
                if !self.eat_punct(")") {
                    return Err(self.error("`)`").hint("an event carries one value: `emit change(v)`"));
                }
                Some(e)
            } else {
                None
            };
            let s = Stmt::Emit(name, value);
            self.stmt_end()?;
            return Ok(s);
        }
        // `key expr`; a property named `key` is still assigned with `key = ..`
        if self.is_ident("key") && !matches!(self.peek_at(1), Tok::Punct(p) if *p == "=") {
            self.next();
            let s = Stmt::Key(self.expr()?);
            self.stmt_end()?;
            return Ok(s);
        }
        let name = self.name("`emit name`, `key value` or `name = value`")?;
        if !self.eat_punct("=") {
            return Err(self.error("`=`").hint("handlers run `emit name`, `key value` or `name = value`"));
        }
        let s = Stmt::Assign(name, self.expr()?);
        self.stmt_end()?;
        Ok(s)
    }

    fn stmt_end(&mut self) -> Result<(), Error> {
        if self.is_punct(";") {
            self.next();
        }
        Ok(())
    }

    fn timing(&mut self) -> Result<Timing, Error> {
        if self.is_ident("spring") {
            let start = self.next().span;
            self.expect_punct("(")?;
            self.parens += 1;
            let mut args = vec![self.expr()?];
            while self.eat_punct(",") {
                args.push(self.expr()?);
            }
            self.parens -= 1;
            let end = self.expect_punct(")")?;
            return Ok(Timing::Spring { args, span: start.to(end) });
        }
        let duration = self.expr()?;
        let easing = match self.peek().tok.clone() {
            Tok::Ident(w) if w == "cubic" => {
                let start = self.next().span;
                self.expect_punct("(")?;
                self.parens += 1;
                let mut args = vec![self.expr()?];
                while self.eat_punct(",") {
                    args.push(self.expr()?);
                }
                self.parens -= 1;
                let end = self.expect_punct(")")?;
                Some(Easing::Cubic(args, start.to(end)))
            }
            Tok::Ident(w) if w != "delay" => Some(Easing::Named(self.name("an easing")?)),
            _ => None,
        };
        let delay = if self.is_ident("delay") {
            self.next();
            Some(self.expr()?)
        } else {
            None
        };
        Ok(Timing::Tween { duration, easing, delay })
    }

    // ---- values and expressions ----------------------------------------

    fn values(&mut self) -> Result<Vec<Expr>, Error> {
        let mut out = vec![self.expr()?];
        loop {
            match self.peek().tok {
                Tok::Newline | Tok::Eof | Tok::Punct(";") | Tok::Punct("}") => return Ok(out),
                Tok::Punct(",") => {
                    self.next();
                }
                _ => {}
            }
            out.push(self.expr()?);
        }
    }

    fn expr(&mut self) -> Result<Expr, Error> {
        let start = self.peek().span;
        self.enter(start)?;
        let r = self.cond();
        self.depth -= 1;
        r
    }

    fn cond(&mut self) -> Result<Expr, Error> {
        let c = self.binary(0)?;
        if self.eat_punct("?") {
            let a = self.expr()?;
            self.expect_punct(":").map_err(|e| e.hint("a condition is written `c ? a : b`"))?;
            let b = self.expr()?;
            let span = c.span.to(b.span);
            return Ok(Expr { kind: ExprKind::Cond(Box::new(c), Box::new(a), Box::new(b)), span });
        }
        Ok(c)
    }

    fn binary(&mut self, level: usize) -> Result<Expr, Error> {
        const LEVELS: [&[&str]; 5] =
            [&["||"], &["&&"], &["==", "!=", "<", "<=", ">", ">="], &["+", "-"], &["*", "/", "%"]];
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        // Each link of `a + b + c …` nests the tree one level deeper (checks,
        // evaluation and drop recurse on it), so it counts against MAX_DEPTH.
        let depth = self.depth;
        let r = loop {
            let op = match &self.peek().tok {
                Tok::Punct(p) if LEVELS[level].contains(p) => *p,
                _ => break Ok(left),
            };
            let at = self.next().span;
            if let Err(e) = self.enter(at) {
                break Err(e);
            }
            let right = match self.binary(level + 1) {
                Ok(r) => r,
                Err(e) => break Err(e),
            };
            let span = left.span.to(right.span);
            left = Expr { kind: ExprKind::Binary(op, Box::new(left), Box::new(right)), span };
            if level == 2 {
                break Ok(left); // comparisons do not chain
            }
        };
        self.depth = depth;
        r
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        for op in ["!", "-"] {
            if self.is_punct(op) {
                let start = self.next().span;
                self.enter(start)?;
                let e = self.unary();
                self.depth -= 1;
                let e = e?;
                let span = start.to(e.span);
                return Ok(Expr { kind: ExprKind::Unary(if op == "!" { "!" } else { "-" }, Box::new(e)), span });
            }
        }
        let e = self.primary()?;
        let depth = self.depth;
        let r = self.postfix(e);
        self.depth = depth;
        r
    }

    /// `a.b.c`, `x[0][1]`: each link nests one level deeper (counts against MAX_DEPTH).
    fn postfix(&mut self, mut e: Expr) -> Result<Expr, Error> {
        loop {
            if self.is_punct(".") || (self.is_punct("[") && self.peek().span.start == e.span.end) {
                let at = self.peek().span;
                self.enter(at)?;
            }
            if self.is_punct(".") {
                self.next();
                let field = self.name("a field name")?;
                let span = e.span.to(field.span);
                e = Expr { kind: ExprKind::Field(Box::new(e), field), span };
            } else if self.is_punct("[") && self.peek().span.start == e.span.end {
                // `list[i]` only without a space: `a [1, 2]` stays two values
                self.next();
                self.parens += 1;
                let i = self.expr();
                self.parens -= 1;
                let i = i?;
                if !self.is_punct("]") {
                    return Err(self.error("`]`"));
                }
                let span = e.span.to(self.next().span);
                e = Expr { kind: ExprKind::Index(Box::new(e), Box::new(i)), span };
            } else {
                return Ok(e);
            }
        }
    }

    fn list(&mut self, close: &str) -> Result<(Vec<Expr>, Span), Error> {
        self.parens += 1;
        let mut out = vec![];
        while !self.is_punct(close) {
            out.push(self.expr()?);
            if !self.eat_punct(",") {
                break;
            }
        }
        self.parens -= 1;
        let end = self.expect_punct(close)?;
        Ok((out, end))
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let t = self.peek().clone();
        let kind = match t.tok {
            Tok::Number(v, u) => {
                self.next();
                ExprKind::Number(v, u)
            }
            Tok::Color(c) => {
                self.next();
                ExprKind::Color(c)
            }
            Tok::Token(name) => {
                self.next();
                ExprKind::Token(name)
            }
            Tok::Str => {
                self.next();
                return self.string(t.span);
            }
            Tok::Punct("(") => {
                self.next();
                self.parens += 1;
                let e = self.expr()?;
                self.parens -= 1;
                let end = self.expect_punct(")")?;
                return Ok(Expr { kind: e.kind, span: t.span.to(end) });
            }
            Tok::Punct("[") => {
                self.next();
                let (items, end) = self.list("]")?;
                return Ok(Expr { kind: ExprKind::List(items), span: t.span.to(end) });
            }
            Tok::Ident(w) => {
                self.next();
                match w.as_str() {
                    "true" => ExprKind::Bool(true),
                    "false" => ExprKind::Bool(false),
                    _ if self.is_punct("(") && self.toks[self.pos].span.start == t.span.end => {
                        self.next();
                        let (args, end) = self.list(")")?;
                        let name = Name { text: w, span: t.span };
                        return Ok(Expr { kind: ExprKind::Call(name, args), span: t.span.to(end) });
                    }
                    _ => ExprKind::Name(w),
                }
            }
            _ => return Err(self.error("a value")),
        };
        Ok(Expr { kind, span: t.span })
    }

    /// Unescapes a string token and parses `{expr}` / `{expr:.N}` parts.
    fn string(&mut self, span: Span) -> Result<Expr, Error> {
        let text = &self.src.text;
        let (a, b) = (span.start + 1, span.end - 1);
        if b - a > MAX_STRING {
            return Err(Error::new(Kind::Limit, self.src, span, format!("string longer than {MAX_STRING} bytes")));
        }
        let mut parts = vec![];
        let mut lit = String::new();
        let mut i = a;
        while i < b {
            let c = text[i..].chars().next().expect("char");
            match c {
                '\\' => {
                    let n = text[i + 1..].chars().next().unwrap_or(' ');
                    lit.push(match n {
                        'n' => '\n',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        _ => {
                            return Err(Error::new(Kind::Lex, self.src, Span::new(i, i + 2), "unknown escape")
                                .hint("escapes are \\\" \\\\ \\n \\t; braces are {{ and }}"));
                        }
                    });
                    i += 1 + n.len_utf8();
                }
                '{' if text[i + 1..b].starts_with('{') => {
                    lit.push('{');
                    i += 2;
                }
                '}' if text[i + 1..b].starts_with('}') => {
                    lit.push('}');
                    i += 2;
                }
                '{' => {
                    let close = text[i..b].find('}').map(|k| i + k).ok_or_else(|| {
                        Error::new(Kind::Syntax, self.src, Span::new(i, b), "`{` without `}` in a string")
                            .hint("write {{ for a literal brace")
                    })?;
                    let mut end = close;
                    let (mut decimals, mut pad) = (None, None);
                    let inner = &text[i + 1..close];
                    // a format after the last `:`: `.D` decimals, `0N` at least N
                    // digits before the point (zeros in front), or `0N.D`
                    if let Some(k) = inner.rfind(':') {
                        let spec = &inner[k + 1..];
                        let digits = |t: &str| !t.is_empty() && t.bytes().all(|d| d.is_ascii_digit());
                        let num = |t: &str| t.parse::<u8>().unwrap_or(u8::MAX).min(20);
                        let (w, d) = spec.split_once('.').map_or((spec, None), |(w, d)| (w, Some(d)));
                        let w_ok = w.is_empty() || (w.len() > 1 && w.starts_with('0') && digits(w));
                        let d_ok = d.is_none_or(digits);
                        if w_ok && d_ok && !(w.is_empty() && d.is_none()) {
                            decimals = d.map(num);
                            pad = (!w.is_empty()).then(|| num(w));
                            end = i + 1 + k;
                        }
                    }
                    if !lit.is_empty() {
                        parts.push(StrPart::Lit(std::mem::take(&mut lit)));
                    }
                    let mut sub = Parser::new(self.src, i + 1, end)?;
                    sub.depth = self.depth;
                    let expr = sub.expr()?;
                    if sub.peek().tok != Tok::Eof {
                        return Err(sub.error("`}`"));
                    }
                    parts.push(StrPart::Expr { expr, decimals, pad });
                    i = close + 1;
                }
                '}' => {
                    return Err(Error::new(Kind::Syntax, self.src, Span::new(i, i + 1), "`}` without `{` in a string")
                        .hint("write }} for a literal brace"));
                }
                c => {
                    lit.push(c);
                    i += c.len_utf8();
                }
            }
        }
        if !lit.is_empty() {
            parts.push(StrPart::Lit(lit));
        }
        Ok(Expr { kind: ExprKind::Str(parts), span })
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The unit of a number literal, for checks.
pub fn unit_name(u: Unit) -> &'static str {
    match u {
        Unit::None => "",
        Unit::Deg => "deg",
        Unit::Ms => "ms",
        Unit::S => "s",
        Unit::Percent => "%",
    }
}
