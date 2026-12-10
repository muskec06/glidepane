# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** user approves docs/kit-v0.md (component list, pictures, language changes L1–L8); then phase-2/02-components-a

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done, waiting for approval | eae9c88 |
| [02-components-a](steps/phase-2/02-components-a.md) | pending | |
| [03-components-b](steps/phase-2/03-components-b.md) | pending | |
| [04-themes](steps/phase-2/04-themes.md) | pending | |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | pending | |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 01-kit-design — done, waiting for approval (eae9c88)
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

### 07c-animations-flutter-videos — done (96f045d)
- What exists: bench/animations/flutter/ (lib/main.dart, build.sh; real springs), run.py `--videos DIR` (ffmpeg x11grab, hstack glidepane|slint|flutter, `rest_frame_diff_vs_glidepane`), bench.yml job `animations` builds all three, uploads animations-ci.json + videos/
- Next step uses: results/2026-12-09-animations-ci.json (`summary.<toolkit>.<animation>`), artifact `animations` videos for the [SCREEN] check
- Run: `xvfb-run -a python3 bench/animations/run.py --runs 3 --videos /tmp/v`
- Measured: CI x86_64 Xvfb, 3 x 9 s per animation, 90 runs (results/2026-12-09-animations-ci.json): dropped frames Glidepane 0 / Slint 0 / Flutter 11; CPU 0.4–1.2 % / 2.3–6.5 % / 16–65 %; peak RSS 19–21 / 122–129 / 232–246 MB; rest frames equal within 0.32 %
- Decision: fixed in 07b's Slint app: screens were centred at (400,240) (component without size), so 07b's Slint numbers were wrong and the file was removed; Slint now exits on a timer (a still screen draws no frames)
- Open: "render" differs in meaning per toolkit; video start offsets differ by start-up time
