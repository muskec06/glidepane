# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** STOP — the user reviews docs/ui-language-v0.md and the file extension; then phase-1/02-parser

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done, waiting for the user's review | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | pending | |
| [03-layout-text](steps/phase-1/03-layout-text.md) | pending | |
| [04-bindings-events](steps/phase-1/04-bindings-events.md) | pending | |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | pending | |
| [06-animation-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 01-language-design — done, waiting for the user's review (ade5943)
- What exists: docs/ui-language-v0.md (10 elements, values, bindings, events, animation, untrusted-input limits, errors, EBNF, not-in-v0 list; reference dashboard in v0 in §8); scripts/count_gp_lines.py
- Next step uses: the EBNF of §11 and the examples of §1/§8 as parser test cases (crates/glidepane-lang)
- Run: `python3 scripts/count_gp_lines.py`
- Measured: dashboard in v0 89 lines (theme 5 + screen 84) vs dashboard.slint 212 = 0.42x (results/2026-12-09-language-v0-lines.json; design, not parsed)
- Decision: D-018 (v0 syntax choices)
- Open: user review of the syntax; file extension (proposal `.gp`, PROJECT.md §11 item 2)

### 06-gate — done, user chose: continue (4bf5c64)
- What exists: scripts/gate_phase0.py (runs CPU/GPU dashboard snapshot tests, reads results, prints §7 targets and §10 kill criteria; `--no-tests`, `--out`), step in render.yml; dev/reports/2026-12-09-phase-0-final.md (+ img/); dev/steps/phase-1/01..08
- Next step uses: dev/steps/phase-1/01-language-design.md (design doc first, STOP for syntax and extension review)
- Run: `python3 scripts/gate_phase0.py`
- Measured: gate PASSED; targets met: CPU 1.08x/1.17x Slint, binary 9.8/6.9 MB, CPU first frame 17.6 ms; not met: GPU vs Flutter only 1.5x (software Vulkan), GPU first frame 162 ms; animation look not measured; code 1.79x Slint (kill limit 2x)
- Decision: D-016 (gate reading of §7/§10)

### 05b-dashboard-window — done (bf7b6aa)
- What exists: examples/dashboard/window.rs (winit window; CpuOut softbuffer with buffer-age damage copy, GpuOut wgpu surface; `run(gpu)`; LAUNCH_EPOCH_US/BENCH_FRAMES protocol); bench.py entries glidepane-cpu/-gpu, `screenshot_diff` vs Flutter; bench.yml builds Glidepane, Flutter runner at 800x480
- Next step uses: results/2026-12-09-dashboard-window-ci.json (all five apps, one run); `cargo build --release -p glidepane --features gpu --example dashboard`
- Run: `xvfb-run -a env BENCH_FRAMES=600 target/release/examples/dashboard [--gpu]`
- Measured (CI Xeon 6975P-C, Xvfb, no GPU): first frame Glidepane CPU 17.6 ms, Slint software 15.5 (event loop start), Slint GL 97.7, Flutter 181, Glidepane GPU 162; frame median Glidepane CPU 0.42 ms, Slint GL 1.71, Flutter 9.7, Glidepane GPU 6.4 (software Vulkan); CPU use 3.3% / 4.2% (Slint sw) / 55% / 213% / 105%; RSS 18 / 20 / 135 / 246 / 164 MB; binary 9.8 MB (CPU+GPU example) vs Slint 13.9, Flutter bundle 24.4
- Decision: D-014 (Flutter at 800x480; old Flutter numbers superseded), D-015 (window mode)
- Open: screenshot diff vs Flutter 3.6–4.0/255 for Slint and Glidepane alike (animation moment differs; not asserted); window has no input handling yet
