# 02 — Parser and loader

**Goal:** v0 files load into a component tree with good errors.

**Read:** docs/ui-language-v0.md (grammar), crates/glidepane-core/src/scene.rs.

**Do**
- crates/glidepane-lang: lexer + parser (hand-written or a permissive crate
  after a check), AST, errors with file:line:column and a hint.
- Loader: AST → component tree; limits from the design (size, depth,
  allowed folders); no I/O beyond reading the given files.
- Errors also as JSON (`{file, line, column, message, hint}`); a schema of
  elements, properties, types and defaults as JSON from the parser's tables
  (docs/ui-language-v0.md §13).
- Tests: every example in the design document parses; one error test per
  error kind; a fuzz-style test with random bytes (no panic).

**Done when:** check clean; all document examples parse; parse time of the
dashboard file in results/.
**Out of scope:** layout, bindings evaluation, rendering.
