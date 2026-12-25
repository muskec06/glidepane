//! Syntax tree of a .gp file (docs/ui-language-v0.md §11).

use crate::error::{Source, Span};
use crate::lexer::Unit;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct File {
    pub source: Arc<Source>,
    pub uses: Vec<Use>,
    pub themes: Vec<Theme>,
    /// `strings` tables (translations): the same shape as a theme, every
    /// value one text.
    pub strings: Vec<Theme>,
    pub components: Vec<Component>,
    pub screens: Vec<Screen>,
}

#[derive(Clone, Debug)]
pub struct Use {
    pub path: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: Name,
    pub tokens: Vec<Property>,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: Name,
    pub ty: Type,
    pub default: Option<Expr>,
}

#[derive(Clone, Debug)]
pub struct Component {
    pub name: Name,
    pub params: Vec<Param>,
    pub base: Name,
    pub body: Block,
}

#[derive(Clone, Debug)]
pub struct Screen {
    pub name: Name,
    pub body: Block,
}

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub items: Vec<Item>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind {
    In,
    Out,
    Prop,
}

#[derive(Clone, Debug)]
pub enum Item {
    Decl { kind: DeclKind, name: Name, ty: Type, default: Option<Expr> },
    Events(Vec<Name>),
    Animate { prop: Name, timing: Timing },
    Handler { event: Name, body: Vec<Stmt> },
    Property(Property),
    Child(Child),
}

#[derive(Clone, Debug)]
pub struct Property {
    pub name: Name,
    /// Space- or comma-separated values (`border: 1 $line`).
    pub values: Vec<Expr>,
}

#[derive(Clone, Debug)]
pub enum Child {
    Element {
        name: Name,
        arg: Option<Expr>,
        block: Block,
    },
    Instance {
        name: Name,
        block: Block,
    },
    /// `repeat item in list`, `repeat item, i in list` (i: the index).
    Repeat {
        var: Name,
        index: Option<Name>,
        over: Expr,
        block: Block,
        span: Span,
    },
    If {
        cond: Expr,
        block: Block,
        span: Span,
    },
}

#[derive(Clone, Debug)]
pub enum Stmt {
    /// `emit name` or `emit name(value)`: the value is `event.value` where
    /// the event is handled.
    Emit(Name, Option<Expr>),
    Assign(Name, Expr),
    /// `key expr`: sends a key (a character or a key name such as `Backspace`)
    /// to the focused element, as the app's `Ui::key` does.
    Key(Expr),
}

#[derive(Clone, Debug)]
pub enum Timing {
    /// `300ms ease-out delay 40ms`.
    Tween {
        duration: Expr,
        easing: Option<Easing>,
        delay: Option<Expr>,
    },
    Spring {
        args: Vec<Expr>,
        span: Span,
    },
}

#[derive(Clone, Debug)]
pub enum Easing {
    Named(Name),
    Cubic(Vec<Expr>, Span),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Float,
    Int,
    Bool,
    String,
    Color,
    Brush,
    Angle,
    Duration,
    Path,
    List(Box<Type>),
}

impl Type {
    pub fn name(&self) -> String {
        match self {
            Type::Float => "float".into(),
            Type::Int => "int".into(),
            Type::Bool => "bool".into(),
            Type::String => "string".into(),
            Type::Color => "color".into(),
            Type::Brush => "brush".into(),
            Type::Angle => "angle".into(),
            Type::Duration => "duration".into(),
            Type::Path => "path".into(),
            Type::List(t) => format!("list<{}>", t.name()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum StrPart {
    Lit(String),
    /// `{expr}`, `{expr:.D}` (D decimals), `{expr:0N}` (at least N digits
    /// before the point, zeros in front) or `{expr:0N.D}`.
    Expr {
        expr: Expr,
        decimals: Option<u8>,
        pad: Option<u8>,
    },
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Number(f64, Unit),
    Str(Vec<StrPart>),
    Color(u32),
    Bool(bool),
    Token(String),
    Name(String),
    Call(Name, Vec<Expr>),
    List(Vec<Expr>),
    Field(Box<Expr>, Name),
    /// `list[i]`: the item, or nothing past the end.
    Index(Box<Expr>, Box<Expr>),
    Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
}

impl Expr {
    /// Visits this expression and all sub-expressions.
    pub fn walk<'a>(&'a self, f: &mut impl FnMut(&'a Expr)) {
        f(self);
        match &self.kind {
            ExprKind::Str(parts) => {
                for p in parts {
                    if let StrPart::Expr { expr, .. } = p {
                        expr.walk(f);
                    }
                }
            }
            ExprKind::Call(_, args) | ExprKind::List(args) => args.iter().for_each(|a| a.walk(f)),
            ExprKind::Field(e, _) | ExprKind::Unary(_, e) => e.walk(f),
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) => {
                a.walk(f);
                b.walk(f);
            }
            ExprKind::Cond(c, a, b) => {
                c.walk(f);
                a.walk(f);
                b.walk(f);
            }
            _ => {}
        }
    }

    /// The literal text of a string without interpolation.
    pub fn plain_str(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Str(parts) if parts.is_empty() => Some(""),
            ExprKind::Str(parts) => match parts.as_slice() {
                [StrPart::Lit(s)] => Some(s),
                _ => None,
            },
            _ => None,
        }
    }
}
