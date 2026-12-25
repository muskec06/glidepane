//! The Glidepane UI language (`.gp`), v0: docs/ui-language-v0.md.
//!
//! ```no_run
//! let loader = glidepane_lang::Loader::for_file("ui/dashboard.gp".as_ref()).unwrap();
//! match loader.load("ui/dashboard.gp".as_ref()) {
//!     Ok(program) => println!("{} elements", program.elements),
//!     Err(errors) => errors.iter().for_each(|e| eprintln!("{e}")),
//! }
//! ```
//! A file is untrusted data: nothing in it is executed, no network is used,
//! and only files inside the allowed folders are read (§9).

pub mod ast;
pub mod check;
pub mod error;
pub mod fmt;
pub mod icons;
pub mod lexer;
pub mod loader;
pub mod parser;
pub mod schema;

pub use error::{Error, Kind, Source, Span, errors_json};
pub use fmt::format_source;
pub use loader::{Limits, Loader, Node, NodeKind, Program};
pub use parser::{parse_file, parse_items};
pub use schema::schema_json;

/// Parses and checks one file from memory (no `use`, no file access):
/// for editors, agents and tests.
pub fn check_source(name: &str, text: &str) -> Result<Program, Vec<Error>> {
    let src = Source::new(name, text);
    let file = parse_file(&src).map_err(|e| vec![e])?;
    if let Some(u) = file.uses.first() {
        return Err(vec![
            Error::new(Kind::File, &src, u.span, "`use` needs files: load with Loader")
                .hint("check_source reads no files"),
        ]);
    }
    let loader = Loader { allowed: vec![], limits: Limits::default(), builtin: Default::default() };
    loader.check_program(vec![file], &[std::path::PathBuf::new()])
}
