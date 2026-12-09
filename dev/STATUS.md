# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/03-layout-text

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | pending | |
| [04-bindings-events](steps/phase-1/04-bindings-events.md) | pending | |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | pending | |
| [06-animation-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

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

### 06-gate — done, user chose: continue (4bf5c64)
- What exists: scripts/gate_phase0.py (runs CPU/GPU dashboard snapshot tests, reads results, prints §7 targets and §10 kill criteria; `--no-tests`, `--out`), step in render.yml; dev/reports/2026-12-09-phase-0-final.md (+ img/); dev/steps/phase-1/01..08
- Next step uses: dev/steps/phase-1/01-language-design.md (design doc first, STOP for syntax and extension review)
- Run: `python3 scripts/gate_phase0.py`
- Measured: gate PASSED; targets met: CPU 1.08x/1.17x Slint, binary 9.8/6.9 MB, CPU first frame 17.6 ms; not met: GPU vs Flutter only 1.5x (software Vulkan), GPU first frame 162 ms; animation look not measured; code 1.79x Slint (kill limit 2x)
- Decision: D-016 (gate reading of §7/§10)
