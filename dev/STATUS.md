# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/02b-text-focus (L1 focus and keys, L3 `input`, TextField; xdotool slider drag and typing under Xvfb)

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-text-focus](steps/phase-2/02-components-a.md) | pending | |
| [03-components-b](steps/phase-2/03-components-b.md) | pending | |
| [04-themes](steps/phase-2/04-themes.md) | pending | |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | pending | |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 02a-input-components — done (5729ca7)
- What exists: examples/ui/kit/input.gp (Icon, Button, IconButton, Toggle, Checkbox, Radio, Slider), examples/ui/controls.gp; language: `emit name(value)`, `event.x/.y/.value`, `on drag`, component `event` relayed to `on name` where used (Env.relay), common property `input`; tests/controls.rs (pointer + 4 snapshots), lang test
- Next step uses: Ui::pointer, `with_event`, Env.relay; kit components as templates for TextField
- Run: `cargo test -p glidepane --test controls`
- Measured: —
- Decision: D-031 (one `event.value`; `input: false` for disabled; unhandled component events dropped; kit in examples/ui/kit/ until packaging in 08)
- Open: no keyboard/focus yet (02b); real-window slider drag not yet checked

### 01-kit-design — done (approved by Claude for the user, D-030) (eae9c88)
- What exists: docs/kit-v0.md (20 components: usage, properties, events, states, motion; language changes L1–L8), examples/ui/kit.gp (mock-ups, one screen per component), tests/kit.rs → snapshots/kit_*.png, docs/kit/kit-sheet.png (all 20)
- Next step uses: kit.gp components as the starting point; L1 focus/keys, L2 event values + `on drag`, L3 `input`, L8 component events
- Run: `cargo test -p glidepane --test kit`
- Measured: —
- Decision: keyframes/sequences stay Rust (no kit need); mock-ups use a `state` parameter to force looks
- Open: pictures not looked at by me (image budget); user checks the sheet

### 08-gate — done, waiting for the user's decision (410a8e7)
- What exists: scripts/gate_phase1.py (tests + .gp dashboard CPU/GPU snapshot, 30 animation summaries, targets per animation, code ratio), run in bench.yml job `animations`; tests/gpu.rs `gpu_gp_dashboard_matches_cpu_snapshot`; dashboard example anim.rs (Recorder moved out of gp.rs); dev/steps/phase-2/01..09; report dev/reports/2026-12-10-phase-1-final.md
- Next step uses: docs/ui-language-v0.md, examples/ui/*.gp, the kit list in phase-2/01
- Run: `python3 scripts/gate_phase1.py --anim results/2026-12-09-animations-ci.json`
- Measured: gate PASSED in CI (bench run 48458706181, gate-phase1.json): 22 of 23 targets met, the last is the user's look check; dropped 0 / 0 / 9; RSS 19–21 / 122–130 / 233–243 MB
- Decision: D-028 (gate compares frame interval p99, not draw time; Phase 2 plan)
- Open: draw time is not comparable across toolkits; real GPU/device not measured
