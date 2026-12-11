# Status

**Phase:** 3 — Devices (Phase 2 gate passed; user chose to continue, D-041; Phase 2 table in dev/history/phase-1.md)
**Next step:** phase-3/02-drm-kms

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | pending | — |
| [03-touch](steps/phase-3/03-touch.md) | pending | — |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | pending | — |
| [05-yocto](steps/phase-3/05-yocto.md) | pending | — |
| [06-device-measure](steps/phase-3/06-device-measure.md) | pending [DEVICE] | — |
| [07-gate](steps/phase-3/07-gate.md) | pending | — |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 01-scope — done
- What exists: D-042 (boards Pi 4/5, i.MX 8M, RK3566/3568, x86_64 PC; DRM/KMS first; Yocto layer only); dev/steps/phase-3/ updated (integration step dropped, gate is 07)
- Next step uses: crates/glidepane/examples/dashboard/window.rs present path; Ui::frame damage rects
- Run: —
- Measured: —
- Decision: D-041 (continue; kit name open until Phase 4), D-042 (scope)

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
