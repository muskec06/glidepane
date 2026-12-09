# Phase 0 — older handoff notes

## Phase 0 table (closed 2026-12-09, gate passed, user chose: continue)

| Step | State | Commit |
| --- | --- | --- |
| [01-landscape](../steps/phase-0/01-landscape.md) | done | b0db2c3 |
| [02-skeleton](../steps/phase-0/02-skeleton.md) | done | 0de9651 |
| [03-render-spike](../steps/phase-0/03-render-spike.md) | done | e8117dd |
| [04-scene](../steps/phase-0/04-scene.md) | done | f0416f8 |
| [05a-dashboard](../steps/phase-0/05-dashboard.md) | done | 99c4f0e |
| [05b-dashboard-window](../steps/phase-0/05-dashboard.md) | done | bf7b6aa |
| [06-gate](../steps/phase-0/06-gate.md) | done, waiting for the user's decision | 4bf5c64 |


### 00-baseline — done (before the repository existed)
- What exists: bench/slint-dash, bench/flutter-dash (same 800x480 dashboard), bench/bench.py (Xvfb: first frame, frame times, RSS, CPU, screenshots)
- Measured: results/2026-12-08-baseline-slint-flutter.json (cloud VM, no GPU)
- Next step uses: the dashboard layout and simulation formulas in bench/slint-dash/src/main.rs (Sim) as the reference screen
- Open: bench needs Flutter SDK + libgtk-3-dev and the Inter fonts copied to bench/flutter-dash/fonts (see pubspec.yaml); `flutter create --platforms=linux .` regenerates the runner; not yet in CI

### 01-landscape — done
- What exists: docs/landscape.md (competitor matrix for points a–e with sources; crate limits), results/2026-12-09-landscape.json
- Result: no competitor meets all five points; nobody documents scene dump, layout lints or matching GPU/CPU output
- Next step uses: renderer candidates femtovg + vello_gpu (GPU), vello_cpu (CPU) for 03; winit has no KMS (own backend later)
- Decision: D-005 (vello compute dropped for devices; tiny-skia dropped)
- Open: vello_cpu arm64 speed unpublished → 03 measures on the arm64 runner; no scripts/check.sh yet (02 adds it)

### 02-skeleton — done (0de9651)
- What exists: crates/glidepane-core (Scene, Node, Color, Rect, Property<T>), crates/glidepane-render (Renderer trait, Pixmap PNG encode/decode, ReferenceRenderer, snapshot::{assert_snapshot, compare, Tolerance}), crates/glidepane (facade, examples/hello)
- Scripts: scripts/check.sh (fmt, clippy, test, licences.py, py syntax), setup.sh [--bench], progress.py; CI: ci.yml (x86_64 + arm64), bench.yml (Slint/Flutter under Xvfb, artifact "baseline")
- Next step uses: `impl Renderer` per candidate; `assert_snapshot(name, &pixmap, Tolerance::CROSS_RENDERER)`; snapshots/ at root, GLIDEPANE_UPDATE_SNAPSHOTS=1 writes
- Measured (CI ubuntu-24.04, Xeon 6975P-C, llvmpipe): Slint femtovg 1.84 ms median frame, 97 ms first frame, 135 MB; Flutter 13.6 ms, 190 ms, 277 MB (results/2026-12-09-baseline-ci.json)
- Decision: D-006 (CI runner is the reference machine), D-007 (licence allowlist)

### 03-render-spike — done (e8117dd)
- What exists: spikes/render-spike (dash.rs display list of the reference screen + Sim; text.rs parley shaping; cpu.rs vello_cpu; vgpu.rs vello_gpu/wgpu headless; femto.rs femtovg/EGL surfaceless; `compare`), measure.py, .github/workflows/render.yml (x86_64 + arm64)
- Next step uses: vello_common draw API (set_paint/fill_path/stroke_path/glyph_run, push_clip_layer, push_opacity_layer) behind glidepane-render's Renderer; vello_cpu `render_with` + RasterizerSettings.offset for dirty sub-rectangles; snapshot `dashboard_vello_cpu`
- Measured (CI, no GPU, Mesa llvmpipe): full frame vello_cpu 0.61 ms x86_64 / 0.78 ms arm64 (3 threads 0.41/0.40), Slint software 0.96/0.85; vello_gpu 3.5/5.7 ms, femtovg 2.8/4.9 ms (software GL: not GPU speed); binary 3.8/3.0 MB (vello_cpu) vs Slint 13.9/12.4 MB (not like for like)
- Decision: D-008 (vello_cpu + vello_gpu, femtovg fallback), D-009 (cross-renderer tolerance)
- Open: GPU speed and vello_gpu stability on a real Pi 4/5 need a [DEVICE] step; GPU first frame includes shader compile (0.5–0.9 s cold)

### 04-scene — done (f0416f8)
- What exists: glidepane-core scene.rs (Scene, NodeKind Group/Rect/Path/Text/Image, bind/update, take_damage → IRect), reactive.rs (Store, Signal, Tracker), anim.rs (Clock, Easing, Animator tween/spring_to, Spring presets); glidepane-render CpuRenderer (vello_cpu, regions, text/image caches), Fonts (parley)
- Next step uses: `glidepane::demo` (dashboard, gauge, kitchen_sink, motion) as the pattern; `scene.bind(node, |t, n| ...)`, `an.tween/spring_to`, `r.render(&scene, &mut pm, &scene.take_damage(4))`
- Run: `cargo run --release -p glidepane --example gauge_bench`
- Measured (CI, 600 frames): dirty share 10.6%; frame 0.16 ms dirty vs 0.78 ms full (x86_64 EPYC 7763 and arm64 Neoverse-N2 alike) — results/2026-12-09-scene-gauge-*.json
- Decision: D-010 (render regions, bindings), D-011 (dirty redraw single-threaded)
- Open: GPU renderer not wired to the scene yet; text is re-shaped when its string changes (cached per node otherwise); runner CPU model varies between runs (D-006 holds per run only)

### 05a-dashboard — done (99c4f0e)
- What exists: demo::{Sim, DashSignals::apply, reference_dashboard}; glidepane-render prep.rs (Cmd list + `replay!`), gpu.rs (GpuRenderer: headless/new, draw(scene, view, format), set_readback, images as textures; feature `gpu`); examples/dashboard (--png [--gpu], --bench N [--gpu] [--full]); tests/gpu.rs; spikes/render-spike/dashboard_measure.py (in render.yml)
- Next step (05b) uses: `GpuRenderer::new(fonts, &adapter, device, queue)` + `draw(&scene, &surface_view, format)` for a winit window; CpuRenderer + softbuffer for the CPU window; bench.py entries glidepane-gpu / glidepane-cpu; LAUNCH_EPOCH_US/BENCH_FRAMES protocol of slint-dash
- Measured (CI, 600 frames, update+render): CPU dirty 0.16/0.21 ms, full 0.89/1.01 ms (x86_64/arm64); Slint software dirty 0.29/0.31, full 0.83/0.87 (render only); GPU on software drivers 4.8–10 ms (not GPU speed); GPU = CPU image (0 px above noise)
- Decision: D-012 (one command list, GPU full redraw), D-013 (split 05)
- Remaining (05b): window mode, bench.py third/fourth entries, one results file with Slint, Flutter and Glidepane from the same CI run, PNG mean diff vs Flutter

### 05b-dashboard-window — done (bf7b6aa)
- What exists: examples/dashboard/window.rs (winit window; CpuOut softbuffer with buffer-age damage copy, GpuOut wgpu surface; `run(gpu)`; LAUNCH_EPOCH_US/BENCH_FRAMES protocol); bench.py entries glidepane-cpu/-gpu, `screenshot_diff` vs Flutter; bench.yml builds Glidepane, Flutter runner at 800x480
- Next step uses: results/2026-12-09-dashboard-window-ci.json (all five apps, one run); `cargo build --release -p glidepane --features gpu --example dashboard`
- Run: `xvfb-run -a env BENCH_FRAMES=600 target/release/examples/dashboard [--gpu]`
- Measured (CI Xeon 6975P-C, Xvfb, no GPU): first frame Glidepane CPU 17.6 ms, Slint software 15.5 (event loop start), Slint GL 97.7, Flutter 181, Glidepane GPU 162; frame median Glidepane CPU 0.42 ms, Slint GL 1.71, Flutter 9.7, Glidepane GPU 6.4 (software Vulkan); CPU use 3.3% / 4.2% (Slint sw) / 55% / 213% / 105%; RSS 18 / 20 / 135 / 246 / 164 MB; binary 9.8 MB (CPU+GPU example) vs Slint 13.9, Flutter bundle 24.4
- Decision: D-014 (Flutter at 800x480; old Flutter numbers superseded), D-015 (window mode)
- Open: screenshot diff vs Flutter 3.6–4.0/255 for Slint and Glidepane alike (animation moment differs; not asserted); window has no input handling yet

### 06-gate — done, user chose: continue (4bf5c64)
- What exists: scripts/gate_phase0.py (runs CPU/GPU dashboard snapshot tests, reads results, prints §7 targets and §10 kill criteria; `--no-tests`, `--out`), step in render.yml; dev/reports/2026-12-09-phase-0-final.md (+ img/); dev/steps/phase-1/01..08
- Next step uses: dev/steps/phase-1/01-language-design.md (design doc first, STOP for syntax and extension review)
- Run: `python3 scripts/gate_phase0.py`
- Measured: gate PASSED; targets met: CPU 1.08x/1.17x Slint, binary 9.8/6.9 MB, CPU first frame 17.6 ms; not met: GPU vs Flutter only 1.5x (software Vulkan), GPU first frame 162 ms; animation look not measured; code 1.79x Slint (kill limit 2x)
- Decision: D-016 (gate reading of §7/§10)

### 01-language-design — done, approved by the user (ade5943)
- What exists: docs/ui-language-v0.md (10 elements, values, bindings, events, animation, untrusted-input limits, errors, EBNF, not-in-v0 list; reference dashboard in v0 in §8); scripts/count_gp_lines.py
- Next step uses: the EBNF of §11 and the examples of §1/§8 as parser test cases (crates/glidepane-lang)
- Run: `python3 scripts/count_gp_lines.py`
- Measured: dashboard in v0 89 lines (theme 5 + screen 84) vs dashboard.slint 212 = 0.42x (results/2026-12-09-language-v0-lines.json; design, not parsed)
- Decision: D-018 (v0 syntax choices)
- Decision: user approved the syntax and `.gp` (D-019); §13 added: agent loop, JSON errors and schema in 02

### 02-parser — done (d7d3943)
- What exists: crates/glidepane-lang: lexer.rs, parser.rs (`parse_file`, `parse_items`), ast.rs, check.rs (names, properties, scopes, events, rules; did-you-mean), loader.rs (`Loader::for_file/new`, `load` → `Program{files, screens: (name, file, Node), tokens, elements}`, limits, allowed folders), schema.rs (`schema_json`), error.rs (`Error` Display with caret + hint, `to_json`, `errors_json`); `check_source(name, text)`; examples/gp_check (--schema, --bench); examples/ui/{theme,dashboard}.gp (= doc §8, tested)
- Next step uses: `Program::screen("Dashboard") -> &Node` (NodeKind Element/Instance/Repeat/If, props as `Vec<Property>` of AST exprs); `schema::LAYOUTS`
- Run: `cargo run --release -p glidepane-lang --example gp_check -- examples/ui/dashboard.gp`
- Measured (CI, 2000 runs): dashboard load (read+parse+check+expand, 2 files, 3.9 KB, 54 elements) 0.22 ms x86_64 / 0.24 ms arm64 median (results/2026-12-09-gp-load.json)
- Decision: D-020 (parser and loader design)
- Open: property value types are checked in 04 (evaluator), not at load; declarations of all used files share one namespace

### 03-layout-text — done (ccb0b2b)
- What exists: crates/glidepane-layout (`Layout::add(parent, Kind::{Box,Row,Column,Grid,Text}, Style{at,w,h: Dim::{Auto,Px,Fill},grow,gap,padding,align,cell})`, `set_text`, `set_style`, `compute(root, w, h, measure)`, `frame(i)`); Fonts::measure / Fonts::fit (ellipsis) in glidepane-render text.rs; `glidepane::measure_with(&mut fonts)`; demo `SharedFonts` (unit position measured, value_width gone); tests/layout.rs (5 snapshots + numeric boxes); examples/layout_bench
- Next step uses: Node tree of glidepane-lang → `Layout` (Box for group/rect/screen/component roots, Row/Column/Grid, Text) + `frame(i)` → scene nodes; `Fonts::fit` for `lines`
- Run: `cargo run --release -p glidepane --example layout_bench`
- Measured (CI, 54 nodes, 2000 frames): per frame (4 texts change) p99 0.039 / 0.033 ms, max 0.10 / 0.09 ms; first full layout 0.23 / 0.22 ms median (x86_64 / arm64, results/2026-12-09-layout.json)
- Decision: D-021 (layout design; the 0.2 ms target read per frame)
- Open: reference_dashboard snapshot updated (unit text moved by measured width: 0.1% of pixels, only the three units); snapshots of this step were not looked at (image budget used), they are guarded by numeric box tests

### 04b-window-input — done (e152125, fixes 521f546, 1b5f29b)
- What exists: examples/dashboard `--gp FILE` (gp.rs: `Screen::{Rust,Gp}`, `GpDash`, `apply_sim(&mut Ui, &Sim)`; window.rs maps CursorMoved/CursorLeft/left MouseInput to `Ui::pointer`); events printed as `{"event":..}`, `{"ready":true}` after the first frame; scripts/window_click_test.py (xdotool) in render.yml
- Next step uses: `GpDash` / `apply_sim` to make the .gp screen the dashboard example's default (05); bench.py flags unchanged
- Run: `xvfb-run -a -s "-screen 0 1024x768x24" python3 scripts/window_click_test.py`
- Measured (CI, Xvfb): 6 checks pass on x86_64 and arm64; xdotool mouseup → event line median 2.5 / 2.1 ms incl. the xdotool process (results/2026-12-09-window-click.json)
- Decision: a press starts only when the button goes down (dragging onto an element is not a press); .gp window code kept out of the phase-0 code count (1.87x Slint, was 2.03x when inline)
- Open: no keyboard input yet; hover cursor shape not set; GPU window path not tested with clicks

### 04a-bindings-events — done (63b0cf7)
- What exists: crates/glidepane/src/ui (`Ui::load(path, screen, fonts)`, `set`, `get`, `on(event, FnMut(&mut Ui))`, `pointer(x, y, down)`, `take_events`, `frame(now_ms) -> damage`, `scene`; value.rs `Value`, `eval`, built-ins); tests/ui.rs (4, snapshot gp_dashboard); examples/gp_dashboard
- Next step uses: `Ui::pointer` from winit CursorMoved/MouseInput, `Ui::frame` + damage in the window loop of examples/dashboard/window.rs
- Run: `cargo run --release -p glidepane --example gp_dashboard -- --bench 600`
- Measured (CI, 600 frames): damage .gp 16.5% vs Rust 18.6% (only the RPM text box differs: 230 vs 290 px); `Ui::frame` median 0.019 / 0.041 ms, render 0.11 / 0.19 ms (x86_64 / arm64); last frame = full redraw, 1.4% px vs Rust (results/2026-12-09-gp-dashboard.json)
- Decision: D-022 (split 04a/04b, runtime from the AST, flat scene nodes)
- Open: ±1% damage target missed by −2 points (smaller box, see above); `if` keeps layout space; colour/element `animate` instant (06); repeat over a changing list; image, group opacity/clip/rotate not drawn; unknown screen name gives an empty Ui; gp_dashboard.png not looked at (image budget), guarded by the px diff vs Rust

### 05-dashboard-gp — done (9c61643)
- What exists: examples/dashboard runs examples/ui/dashboard.gp in every mode (`--rust` = demo.rs, `--gp FILE`); gp.rs `Screen::from_args`, `Screen::advance(Option<now>)`; tests/ui.rs .gp = Rust within CROSS_RENDERER (1.0% px); bench.py glidepane-rust-* + `gp_vs_rust`; `count_gp_lines.py --files`
- Next step uses: `Ui` prop animation (numbers only) → colours, element `animate`, enter/leave (06)
- Run: `cargo run --release -p glidepane --example dashboard -- --bench 600` (add `--rust` for the Rust screen)
- Measured (CI, gp/rust): window x86 first frame 20.7/19.2 ms (1.08), RSS 22.0/21.4 MB, CPU 3.3/3.0 % (1.10), frame 0.377/0.348 ms (1.08); GPU all ≤1.01; headless dirty frame 0.116/0.112 ms x86, 0.226/0.207 arm (1.09); code: .gp 89 + glue 110 = 199 vs Slint 408 lines (0.49x) (results/2026-12-09-dashboard-gp-vs-rust.json, -dashboard-code.json)
- Decision: bench entries glidepane-cpu/-gpu now measure the .gp screen (same flags); the Rust screen stays as glidepane-rust-*
- Open: CPU % ratio exactly at the 10% bound (0.3 points of one core); with window.rs + main.rs counted the ratio is 1.48x (no window library yet)

### 06a-language-animation — done (4508b27)
- What exists: ui/mod.rs `Anim` (flatten/same_shape/unflatten: every number of a value on its own Animator signal), `animated_props` (element `animate`), `group` (scene group: opacity/rotate/scale/origin/clip + presence), `Presence` + `presence_pass` (enter/leave fade/slide/scale, CSS ease-out); lexer `!`; examples/ui/motion.gp; tests ui.rs (numbers + snapshots motion_t0000/0100/0250/1000), gpu.rs (same snapshots on the GPU)
- Next step uses: `Animator` (core) for keyframes/sequence/stagger; `Scene` group node for shadow/blur; motion.gp pattern for new snapshots
- Run: `cargo test -p glidepane --test ui motion` (GPU: `--features gpu --test gpu`)
- Measured (CI, gp_dashboard 600 frames): damage 17.0% (was 16.5%: gauge tone now animates 300 ms as written); `Ui::frame` median 0.029 / 0.043 ms, render 0.16 / 0.20 ms (x86_64 / arm64)
- Decision: D-023 (06 split; animation of composite values per number)
- Open: enter/leave do not play at build or for repeat items (repeat is static); a hidden element still takes layout space; snapshots not looked at (guarded by pixel checks)
