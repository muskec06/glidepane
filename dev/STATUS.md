# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/04-bindings-events

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | done | ccb0b2b |
| [04-bindings-events](steps/phase-1/04-bindings-events.md) | pending | |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | pending | |
| [06-animation-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 03-layout-text — done (ccb0b2b)
- What exists: crates/glidepane-layout (`Layout::add(parent, Kind::{Box,Row,Column,Grid,Text}, Style{at,w,h: Dim::{Auto,Px,Fill},grow,gap,padding,align,cell})`, `set_text`, `set_style`, `compute(root, w, h, measure)`, `frame(i)`); Fonts::measure / Fonts::fit (ellipsis) in glidepane-render text.rs; `glidepane::measure_with(&mut fonts)`; demo `SharedFonts` (unit position measured, value_width gone); tests/layout.rs (5 snapshots + numeric boxes); examples/layout_bench
- Next step uses: Node tree of glidepane-lang → `Layout` (Box for group/rect/screen/component roots, Row/Column/Grid, Text) + `frame(i)` → scene nodes; `Fonts::fit` for `lines`
- Run: `cargo run --release -p glidepane --example layout_bench`
- Measured (CI, 54 nodes, 2000 frames): per frame (4 texts change) p99 0.039 / 0.033 ms, max 0.10 / 0.09 ms; first full layout 0.23 / 0.22 ms median (x86_64 / arm64, results/2026-12-09-layout.json)
- Decision: D-021 (layout design; the 0.2 ms target read per frame)
- Open: reference_dashboard snapshot updated (unit text moved by measured width: 0.1% of pixels, only the three units); snapshots of this step were not looked at (image budget used), they are guarded by numeric box tests

### 02-parser — done (d7d3943)
- What exists: crates/glidepane-lang: lexer.rs, parser.rs (`parse_file`, `parse_items`), ast.rs, check.rs (names, properties, scopes, events, rules; did-you-mean), loader.rs (`Loader::for_file/new`, `load` → `Program{files, screens: (name, file, Node), tokens, elements}`, limits, allowed folders), schema.rs (`schema_json`), error.rs (`Error` Display with caret + hint, `to_json`, `errors_json`); `check_source(name, text)`; examples/gp_check (--schema, --bench); examples/ui/{theme,dashboard}.gp (= doc §8, tested)
- Next step uses: `Program::screen("Dashboard") -> &Node` (NodeKind Element/Instance/Repeat/If, props as `Vec<Property>` of AST exprs); `schema::LAYOUTS`
- Run: `cargo run --release -p glidepane-lang --example gp_check -- examples/ui/dashboard.gp`
- Measured (CI, 2000 runs): dashboard load (read+parse+check+expand, 2 files, 3.9 KB, 54 elements) 0.22 ms x86_64 / 0.24 ms arm64 median (results/2026-12-09-gp-load.json)
- Decision: D-020 (parser and loader design)
- Open: property value types are checked in 04 (evaluator), not at load; declarations of all used files share one namespace

### 01-language-design — done, approved by the user (ade5943)
- What exists: docs/ui-language-v0.md (10 elements, values, bindings, events, animation, untrusted-input limits, errors, EBNF, not-in-v0 list; reference dashboard in v0 in §8); scripts/count_gp_lines.py
- Next step uses: the EBNF of §11 and the examples of §1/§8 as parser test cases (crates/glidepane-lang)
- Run: `python3 scripts/count_gp_lines.py`
- Measured: dashboard in v0 89 lines (theme 5 + screen 84) vs dashboard.slint 212 = 0.42x (results/2026-12-09-language-v0-lines.json; design, not parsed)
- Decision: D-018 (v0 syntax choices)
- Decision: user approved the syntax and `.gp` (D-019); §13 added: agent loop, JSON errors and schema in 02
