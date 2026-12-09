# Status

**Phase:** 0 — Proof
**Next step:** phase-0/05b-dashboard-window

| Step | State | Commit |
| --- | --- | --- |
| [01-landscape](steps/phase-0/01-landscape.md) | done | b0db2c3 |
| [02-skeleton](steps/phase-0/02-skeleton.md) | done | 0de9651 |
| [03-render-spike](steps/phase-0/03-render-spike.md) | done | e8117dd |
| [04-scene](steps/phase-0/04-scene.md) | done | f0416f8 |
| [05a-dashboard](steps/phase-0/05-dashboard.md) | done | 99c4f0e |
| [05b-dashboard-window](steps/phase-0/05-dashboard.md) | pending | |
| [06-gate](steps/phase-0/06-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 05a-dashboard — done (99c4f0e)
- What exists: demo::{Sim, DashSignals::apply, reference_dashboard}; glidepane-render prep.rs (Cmd list + `replay!`), gpu.rs (GpuRenderer: headless/new, draw(scene, view, format), set_readback, images as textures; feature `gpu`); examples/dashboard (--png [--gpu], --bench N [--gpu] [--full]); tests/gpu.rs; spikes/render-spike/dashboard_measure.py (in render.yml)
- Next step (05b) uses: `GpuRenderer::new(fonts, &adapter, device, queue)` + `draw(&scene, &surface_view, format)` for a winit window; CpuRenderer + softbuffer for the CPU window; bench.py entries glidepane-gpu / glidepane-cpu; LAUNCH_EPOCH_US/BENCH_FRAMES protocol of slint-dash
- Measured (CI, 600 frames, update+render): CPU dirty 0.16/0.21 ms, full 0.89/1.01 ms (x86_64/arm64); Slint software dirty 0.29/0.31, full 0.83/0.87 (render only); GPU on software drivers 4.8–10 ms (not GPU speed); GPU = CPU image (0 px above noise)
- Decision: D-012 (one command list, GPU full redraw), D-013 (split 05)
- Remaining (05b): window mode, bench.py third/fourth entries, one results file with Slint, Flutter and Glidepane from the same CI run, PNG mean diff vs Flutter

### 04-scene — done (f0416f8)
- What exists: glidepane-core scene.rs (Scene, NodeKind Group/Rect/Path/Text/Image, bind/update, take_damage → IRect), reactive.rs (Store, Signal, Tracker), anim.rs (Clock, Easing, Animator tween/spring_to, Spring presets); glidepane-render CpuRenderer (vello_cpu, regions, text/image caches), Fonts (parley)
- Next step uses: `glidepane::demo` (dashboard, gauge, kitchen_sink, motion) as the pattern; `scene.bind(node, |t, n| ...)`, `an.tween/spring_to`, `r.render(&scene, &mut pm, &scene.take_damage(4))`
- Run: `cargo run --release -p glidepane --example gauge_bench`
- Measured (CI, 600 frames): dirty share 10.6%; frame 0.16 ms dirty vs 0.78 ms full (x86_64 EPYC 7763 and arm64 Neoverse-N2 alike) — results/2026-12-09-scene-gauge-*.json
- Decision: D-010 (render regions, bindings), D-011 (dirty redraw single-threaded)
- Open: GPU renderer not wired to the scene yet; text is re-shaped when its string changes (cached per node otherwise); runner CPU model varies between runs (D-006 holds per run only)

### 03-render-spike — done (e8117dd)
- What exists: spikes/render-spike (dash.rs display list of the reference screen + Sim; text.rs parley shaping; cpu.rs vello_cpu; vgpu.rs vello_gpu/wgpu headless; femto.rs femtovg/EGL surfaceless; `compare`), measure.py, .github/workflows/render.yml (x86_64 + arm64)
- Next step uses: vello_common draw API (set_paint/fill_path/stroke_path/glyph_run, push_clip_layer, push_opacity_layer) behind glidepane-render's Renderer; vello_cpu `render_with` + RasterizerSettings.offset for dirty sub-rectangles; snapshot `dashboard_vello_cpu`
- Measured (CI, no GPU, Mesa llvmpipe): full frame vello_cpu 0.61 ms x86_64 / 0.78 ms arm64 (3 threads 0.41/0.40), Slint software 0.96/0.85; vello_gpu 3.5/5.7 ms, femtovg 2.8/4.9 ms (software GL: not GPU speed); binary 3.8/3.0 MB (vello_cpu) vs Slint 13.9/12.4 MB (not like for like)
- Decision: D-008 (vello_cpu + vello_gpu, femtovg fallback), D-009 (cross-renderer tolerance)
- Open: GPU speed and vello_gpu stability on a real Pi 4/5 need a [DEVICE] step; GPU first frame includes shader compile (0.5–0.9 s cold)
