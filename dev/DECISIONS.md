# Decisions

`D-NNN | date | step | decision | reason`

| D-001 | 2026-12-09 | start | Build a toolkit (Glidepane) first, the HMI kit (formerly Kadran) on top of it later | user decision; Slint's free licence excludes embedded, Flutter is heavy (baseline results) |
| D-002 | 2026-12-09 | start | Phases 0–2 are tested on Linux only (cloud + GitHub Actions) | user decision, speed |
| D-003 | 2026-12-09 | start | Reuse existing crates for rendering, text, layout, windowing; wrap and pin them | size of the work (PROJECT.md §6) |
| D-004 | 2026-12-09 | start | Licence: AGPL-3.0-only, plus a commercial licence and support sold by the copyright holder (Mustafa Keceli); dependencies permissive only; outside contributions need a contributor agreement | user decision: keep the right to sell licences and support (PROJECT.md §12) |
| D-005 | 2026-12-09 | 01-landscape | Device GPU renderer candidates are femtovg and vello_gpu; vello (compute) is dropped for devices; CPU candidate is vello_cpu, not tiny-skia | vello needs compute shaders (not on GLES 2.0/3.0, experimental upstream); tiny-skia has no text, blur or layers (docs/landscape.md §2) |
| D-006 | 2026-12-09 | 02-skeleton | Reference machine for speed comparisons is the GitHub ubuntu-24.04 runner; bench.yml runs Slint/Flutter there and our numbers are compared within the same run type | same-machine comparisons; the cloud session's VM differs |
| D-007 | 2026-12-09 | 02-skeleton | Dependency licence allowlist: MIT, MIT-0, Apache-2.0 (+LLVM exception), BSD-2/3, 0BSD, ISC, Zlib, Unicode-3.0/DFS-2016, BSL-1.0, CC0-1.0, Unlicense (scripts/licences.py) | all permissive, compatible with selling a commercial licence (D-004) |
| D-008 | 2026-12-09 | 03-render-spike | Renderers: vello_cpu 0.5 (CPU) and vello_gpu 0.5 on wgpu 30 (GPU, GLES 3.0+/Vulkan); GLES 2.0-only boards use the CPU renderer; femtovg stays the fallback if vello_gpu fails on a real Pi | CI full frame: vello_cpu 0.61 ms x86_64 / 0.78 ms arm64 vs Slint software 0.96 / 0.85 ms; vello_gpu output = vello_cpu within 2/255, femtovg differs on 1.8% of pixels (glyph AA); one scene API for both (results/2026-12-09-render-*.json) |
| D-009 | 2026-12-09 | 03-render-spike | Tolerance::CROSS_RENDERER = differences above 8/255 on at most 3% of pixels | measured CPU/GPU differences are edge and glyph anti-aliasing |
| D-010 | 2026-12-09 | 04-scene | Renderer::render draws only the given regions (empty = nothing, `scene.full_rect()` = all); bindings are closures over signals re-run only when a read signal's version changed | no hidden full redraws (a bug found while measuring); simple, testable dependency tracking |
| D-011 | 2026-12-09 | 04-scene | Dirty-region redraws stay single-threaded; extra vello_cpu threads only pay off for full frames | CI: dirty 0.16 ms (0 threads) vs 0.23–0.26 ms (3 threads); full 0.78 vs 0.47–0.55 ms |
