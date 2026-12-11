# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/09-gate — waiting for the user: continue / change / stop, HMI kit name, Phase 3 scope (dev/steps/phase-3/)

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-focus-keys](steps/phase-2/02-components-a.md) | done | aa6185d |
| [02c-text-field](steps/phase-2/02-components-a.md) | done | 35c72a5 |
| [03a-display](steps/phase-2/03-components-b.md) | done | 0a723e7 |
| [03b-overlays](steps/phase-2/03-components-b.md) | done | 8f77223 |
| [03c-scroll-bench](steps/phase-2/03-components-b.md) | done | 9c40916 |
| [04-themes](steps/phase-2/04-themes.md) | done | baa9002 |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | done | e057d1b |
| [06a-scene-dump](steps/phase-2/06-scene-dump-lints.md) | done | a67fbc9 |
| [06b-lints](steps/phase-2/06-scene-dump-lints.md) | done | 02feea8 |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | done | 946f679 |
| [08-docs](steps/phase-2/08-docs.md) | done | afda4d3 |
| [09-gate](steps/phase-2/09-gate.md) | gate passed in CI; user decision pending | 74322ec |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 09-gate — gate passed, decision pending (74322ec)
- What exists: scripts/gate_phase2.py (KIT map: component -> example, snapshots, test; lint sweep; scripted MCP session; window bench with peak RSS; reload bench), render.yml step; results/2026-12-11-gate-phase2-{x86_64,ci}.json; dev/steps/phase-3/ (proposal); report dev/reports/2026-12-11-phase-2-final.md
- Next step uses: the user's answers (go/stop, kit name, Phase 3 scope) -> DECISIONS, then phase-3/01
- Run: `xvfb-run -a python3 scripts/gate_phase2.py --no-tests`
- Measured: CI x86_64/arm64: kit window frame p99 0.18/0.14 ms, peak RSS 23.3/21.6 MB; reload p99 4.2/3.4 ms; MCP session 17/13 ms
- Decision: D-040 (gate counts display-only components by a state/motion test; kit docs show real-component snapshots)
- Open: no board, touch or DRM/KMS numbers (Phase 3)

### 08-docs — done (afda4d3)
- What exists: docs/guide (getting-started, kit, motion, tools); examples/guide/*.gp + examples/guide_app.rs; built-in kit `use "@kit"` (Loader::with_builtin, ui::KIT, ui::loader_for); tests/docs.rs (blocks = files, guide examples load/lint/render to snapshots/guide_*.png, links exist, @kit closed); README rewritten
- Next step uses: README "Measured" table, results/, docs/guide for the gate check of "a newcomer builds a screen from the docs"
- Run: `cargo test -p glidepane --test docs`
- Measured: — (docs only)
- Decision: D-039 (kit built into the binary as `@kit`; every gp/rust doc block is a file checked by tests)
- Open: ui-language-v0.md fragments are covered by the existing parse test, not the file rule; kit-v0.md is the design doc (kept)

### 07-mcp-server — done (946f679)
- What exists: bin `glidepane` (src/main.rs: check, lint, dump, render, mcp), session.rs (Session::new(allowed), Session::tools, Session::call -> Output), mcp.rs (serve: initialize, ping, tools/list, tools/call), Ui::load_in(allowed), Ui::screen_names/get_json/values_json; serde_json; docs/mcp.md; tests/mcp.rs (agent session over the protocol, refusals, command)
- Next step uses: docs/mcp.md, docs/ui-language-v0.md, docs/kit-v0.md, results/ for the README (08)
- Run: `cargo run -p glidepane -- mcp --allow-dir examples/ui`
- Measured: release binary 4.9 MB; check gallery 8.1 ms, render 27 ms, MCP session 28 ms (Xeon 2.1 GHz, results/2026-12-11-glidepane-cli-x86_64.json)
- Decision: D-038 (serde_json for JSON input; one session per process; load .gp only; time moves only with `frame`; load settles 1000 ms)
- Open: no window mode in the MCP server; no MCP client tested other than the test harness
