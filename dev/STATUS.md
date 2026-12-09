# Status

**Phase:** 0 — Proof
**Next step:** STOP — Phase 0 gate passed; the user decides (continue / HMI kit on Slint or Flutter / stop). On "continue": phase-1/01-language-design

| Step | State | Commit |
| --- | --- | --- |
| [01-landscape](steps/phase-0/01-landscape.md) | done | b0db2c3 |
| [02-skeleton](steps/phase-0/02-skeleton.md) | done | 0de9651 |
| [03-render-spike](steps/phase-0/03-render-spike.md) | done | e8117dd |
| [04-scene](steps/phase-0/04-scene.md) | done | f0416f8 |
| [05a-dashboard](steps/phase-0/05-dashboard.md) | done | 99c4f0e |
| [05b-dashboard-window](steps/phase-0/05-dashboard.md) | done | bf7b6aa |
| [06-gate](steps/phase-0/06-gate.md) | done, waiting for the user's decision | GATE_HASH |

**Phase 1 — Engine (prepared, starts after the decision)**

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | pending | |
| [02-parser](steps/phase-1/02-parser.md) | pending | |
| [03-layout-text](steps/phase-1/03-layout-text.md) | pending | |
| [04-bindings-events](steps/phase-1/04-bindings-events.md) | pending | |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | pending | |
| [06-animation-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 06-gate — done, waiting for the user's decision (GATE_HASH)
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

### 05a-dashboard — done (99c4f0e)
- What exists: demo::{Sim, DashSignals::apply, reference_dashboard}; glidepane-render prep.rs (Cmd list + `replay!`), gpu.rs (GpuRenderer: headless/new, draw(scene, view, format), set_readback, images as textures; feature `gpu`); examples/dashboard (--png [--gpu], --bench N [--gpu] [--full]); tests/gpu.rs; spikes/render-spike/dashboard_measure.py (in render.yml)
- Next step (05b) uses: `GpuRenderer::new(fonts, &adapter, device, queue)` + `draw(&scene, &surface_view, format)` for a winit window; CpuRenderer + softbuffer for the CPU window; bench.py entries glidepane-gpu / glidepane-cpu; LAUNCH_EPOCH_US/BENCH_FRAMES protocol of slint-dash
- Measured (CI, 600 frames, update+render): CPU dirty 0.16/0.21 ms, full 0.89/1.01 ms (x86_64/arm64); Slint software dirty 0.29/0.31, full 0.83/0.87 (render only); GPU on software drivers 4.8–10 ms (not GPU speed); GPU = CPU image (0 px above noise)
- Decision: D-012 (one command list, GPU full redraw), D-013 (split 05)
- Remaining (05b): window mode, bench.py third/fourth entries, one results file with Slint, Flutter and Glidepane from the same CI run, PNG mean diff vs Flutter

