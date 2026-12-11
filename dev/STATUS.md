# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/08-docs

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
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 07-mcp-server — done (946f679)
- What exists: bin `glidepane` (src/main.rs: check, lint, dump, render, mcp), session.rs (Session::new(allowed), Session::tools, Session::call -> Output), mcp.rs (serve: initialize, ping, tools/list, tools/call), Ui::load_in(allowed), Ui::screen_names/get_json/values_json; serde_json; docs/mcp.md; tests/mcp.rs (agent session over the protocol, refusals, command)
- Next step uses: docs/mcp.md, docs/ui-language-v0.md, docs/kit-v0.md, results/ for the README (08)
- Run: `cargo run -p glidepane -- mcp --allow-dir examples/ui`
- Measured: release binary 4.9 MB; check gallery 8.1 ms, render 27 ms, MCP session 28 ms (Xeon 2.1 GHz, results/2026-12-11-glidepane-cli-x86_64.json)
- Decision: D-038 (serde_json for JSON input; one session per process; load .gp only; time moves only with `frame`; load settles 1000 ms)
- Open: no window mode in the MCP server; no MCP client tested other than the test harness

### 06b-lints — done (02feea8)
- What exists: ui/lint.rs (Ui::lint, Ui::lint_screen -> Option<Vec<Lint>>, lints_json, contrast(); rules text-fit, contrast, target-size, off-screen, unused); LBind.overlay; `dashboard --gp F --lint` (exit 1 on lints); tests/lint.rs + tests/lint/*_bad.gp / *_ok.gp
- Next step uses: Ui::dump, Ui::lint + lints_json, Ui::reload, set_theme for the MCP tools and the `glidepane` command
- Run: `cargo test -p glidepane --test lint`
- Measured: — (lint time not measured)
- Decision: D-037 (WCAG AA numbers, 24 px targets, disabled exempt, clipped content exempt; dashboard and kit.gp linted in dark only, kit screens in all themes)
- Open: contrast ignores opacity, shadows, images and paths below text; lints see the current state only (hover/open states need input first)

### 06a-scene-dump — done (a67fbc9)
- What exists: ui/dump.rs (Ui::dump, Ui::dump_screen(name) -> Option<String>, value_json); LBind.parent/comp; `dashboard --gp F --dump out.json|- [--at MS]`; tests/dump.rs (golden snapshots/dump_controls.json, input/theme/if)
- Next step uses: lbinds (el, props, frame, gone, comp), targets, value_json; lints can walk the same tree and report element ids and boxes
- Run: `cargo run -p glidepane --example dashboard -- --gp examples/ui/controls.gp --dump -`
- Measured: — (dump time not measured)
- Decision: D-036 (06 split into 06a dump / 06b lints; hidden elements only counted; boxes are layout boxes before group transforms)
- Open: no `glidepane` CLI yet (07); enter/slide transforms not in boxes
