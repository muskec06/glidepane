### 06b-motion-effects — done (356eb21)
- What exists: core anim `Animator::keyframes / sequence(&[Step]) / stagger / tween_after` (`Motion::Keys`); scene `NodeKind::Shadow{rect, blur, color}`, `Group.blur`; prep `Cmd::Shadow`, `Cmd::Push.blur` (vello `fill_blurred_rounded_rect`, `gaussian_blur` filter layer, both paths); ui rect `shadow`, group `blur`; tests/common (motion_core, effects), tests/motion.rs, gpu.rs
- Next step uses: one `Ui` holding two screens (screen root = scene group), `Animator::tween` on a per-screen position/opacity signal (06c)
- Run: `cargo test -p glidepane --test motion` (GPU: `--features gpu --test gpu`)
- Measured: nothing timed; GPU = CPU snapshots within CROSS_RENDERER (local lavapipe, CI)
- Decision: D-024 (06c split off; shadow/blur on both paths; group `blur` added to the language; CSS blur radii)
- Open: keyframes/sequence/stagger are Rust API only — a `.gp` syntax for them is a language change for the user to approve; blur cost not measured

### 06c-page-transition — done (ae9e0f9)
- What exists: ui `ScreenState` (env, layout root, scene group with pos/alpha signals, own background), `Ui::show(name, Transition::{None,Fade,Slide,SlideBack})`, `current_screen()`; `set` writes every built screen; scene `to_pixels` overflow fix; examples/ui/pages.gp; tests motion.rs `page_transition_slide_and_fade`, gpu.rs
- Next step uses: motion.gp / pages.gp / effects.gp patterns and `Animator` keyframes for the reference animations (07)
- Run: `cargo test -p glidepane --test motion`
- Measured: nothing timed; GPU = CPU snapshots within CROSS_RENDERER (local lavapipe and CI)
- Decision: D-025 (blur stays; keyframes Rust API in v0; screens share one Ui and scene)
- Open: hidden screens keep their bindings running (cost not measured); screens of other files need another `Ui`

### 07a-animations-glidepane — done (cf355f9)
- What exists: bench/animations/README.md (spec of 10 animations, `in step: int` +1 every 1500 ms), glidepane.gp (10 screens), run.py (Xvfb runs, wait4 CPU/RSS, frame dumps); dashboard example `--gp F --screen NAME`, `--png --at MS`, `ANIM_SECONDS` (gp.rs `Recorder`); tests/animations.rs + snapshots/refanim_*
- Next step uses: same spec/README for Slint and Flutter apps; run.py output shape (`animations.<name>.{render_median_ms, interval_p99_ms, dropped, cpu_percent, peak_rss_mb}`); frames out/anim/<name>_tNNNN.png
- Run: `xvfb-run -a python3 bench/animations/run.py --runs 3 --frames /tmp/anim`
- Measured: CI Xvfb, 3 runs x 9 s, x86_64 and aarch64 (results/2026-12-09-animations-glidepane.json): 0 dropped frames in all 10; render median 0.05–1.23 ms; interval p99 ≤ 17.8 ms; CPU 0.5–2.1 %; peak RSS 17–21.5 MB
- Decision: D-026 (07 split; cascade uses 8 literal durations because v0 durations must be literal)
- Open: phase-0 code count now 1.83x Slint (limit 2x)

### 07b-animations-slint — done (40546d2)
- What exists: bench/animations/slint/ (ui/anims.slint, `slint-anims --screen NAME`, ANIM_SECONDS → raw frames); run.py now runs toolkits glidepane/slint/flutter with one rule (frames in [k·1500, k·1500+window], interval > 25 ms = drop), raw `runs` + `summary`; Glidepane frames carry an idle flag; bench.yml job `animations`
- Next step uses: same CLI contract for Flutter (`--screen NAME`, `step` +1 every 1500 ms, ANIM_SECONDS → `{"mode":"anim","frames":[[t,render],...]}`), binary path in run.py TOOLKITS["flutter"]
- Run: `xvfb-run -a python3 bench/animations/run.py --toolkits glidepane,slint`
- Measured: superseded — Slint screens were drawn offset (fixed in 07c); see 07c
- Decision: D-027 (Slint on femtovg; springs approximated by ease-out-back / ease-out-elastic)
- Open: "render" is not the same quantity across toolkits (documented in README)

### 07c-animations-flutter-videos — done (96f045d)
- What exists: bench/animations/flutter/ (lib/main.dart, build.sh; real springs), run.py `--videos DIR` (ffmpeg x11grab, hstack glidepane|slint|flutter, `rest_frame_diff_vs_glidepane`), bench.yml job `animations` builds all three, uploads animations-ci.json + videos/
- Next step uses: results/2026-12-09-animations-ci.json (`summary.<toolkit>.<animation>`), artifact `animations` videos for the [SCREEN] check
- Run: `xvfb-run -a python3 bench/animations/run.py --runs 3 --videos /tmp/v`
- Measured: CI x86_64 Xvfb, 3 x 9 s per animation, 90 runs (results/2026-12-09-animations-ci.json): dropped frames Glidepane 0 / Slint 0 / Flutter 11; CPU 0.4–1.2 % / 2.3–6.5 % / 16–65 %; peak RSS 19–21 / 122–129 / 232–246 MB; rest frames equal within 0.32 %
- Decision: fixed in 07b's Slint app: screens were centred at (400,240) (component without size), so 07b's Slint numbers were wrong and the file was removed; Slint now exits on a timer (a still screen draws no frames)
- Open: "render" differs in meaning per toolkit; video start offsets differ by start-up time


### 08-gate — done, waiting for the user's decision (410a8e7)
- What exists: scripts/gate_phase1.py (tests + .gp dashboard CPU/GPU snapshot, 30 animation summaries, targets per animation, code ratio), run in bench.yml job `animations`; tests/gpu.rs `gpu_gp_dashboard_matches_cpu_snapshot`; dashboard example anim.rs (Recorder moved out of gp.rs); dev/steps/phase-2/01..09; report dev/reports/2026-12-10-phase-1-final.md
- Next step uses: docs/ui-language-v0.md, examples/ui/*.gp, the kit list in phase-2/01
- Run: `python3 scripts/gate_phase1.py --anim results/2026-12-09-animations-ci.json`
- Measured: gate PASSED in CI (bench run 48458706181, gate-phase1.json): 22 of 23 targets met, the last is the user's look check; dropped 0 / 0 / 9; RSS 19–21 / 122–130 / 233–243 MB
- Decision: D-028 (gate compares frame interval p99, not draw time; Phase 2 plan)
- Open: draw time is not comparable across toolkits; real GPU/device not measured

### 01-kit-design — done (approved by Claude for the user, D-030) (eae9c88)
- What exists: docs/kit-v0.md (20 components: usage, properties, events, states, motion; language changes L1–L8), examples/ui/kit.gp (mock-ups, one screen per component), tests/kit.rs → snapshots/kit_*.png, docs/kit/kit-sheet.png (all 20)
- Next step uses: kit.gp components as the starting point; L1 focus/keys, L2 event values + `on drag`, L3 `input`, L8 component events
- Run: `cargo test -p glidepane --test kit`
- Measured: —
- Decision: keyframes/sequences stay Rust (no kit need); mock-ups use a `state` parameter to force looks
- Open: pictures not looked at by me (image budget); user checks the sheet

### 02a-input-components — done (5729ca7)
- What exists: examples/ui/kit/input.gp (Icon, Button, IconButton, Toggle, Checkbox, Radio, Slider), examples/ui/controls.gp; language: `emit name(value)`, `event.x/.y/.value`, `on drag`, component `event` relayed to `on name` where used (Env.relay), common property `input`; tests/controls.rs (pointer + 4 snapshots), lang test
- Next step uses: Ui::pointer, `with_event`, Env.relay; kit components as templates for TextField
- Run: `cargo test -p glidepane --test controls`
- Measured: —
- Decision: D-031 (one `event.value`; `input: false` for disabled; unhandled component events dropped; kit in examples/ui/kit/ until packaging in 08)
- Open: no keyboard/focus yet (02b); real-window slider drag not yet checked

### 02b-focus-keys — done (aa6185d)
- What exists: language: common `focusable`, builtin `focused`, handlers `on key` (`event.key`), `on focus`, `on blur`; ui/mod.rs `Ui::key` (Tab order, Enter/Space click), `set_focus`, `can_focus`; handlers run `prop_pass` first; kit focus rings + slider keys; dashboard window.rs maps winit keys
- Next step uses: `Ui::key(name)`, `focused`, `on key` for the caret/editing of `field`
- Run: `cargo test -p glidepane --test controls`
- Measured: —
- Decision: D-032 (text element named `field`; ring shows on click focus too; key names)
- Open: slider track/knob were not drawn in 02a (children used own `w`); fixed, a lint for own-size self reference goes to 06; real-window keys not yet checked (02c xdotool)

### 02c-text-field — done (35c72a5)
- What exists: element `field` (ui/field.rs `Edit::key`, `caret_at`; mod.rs `paint_field`, `edit`, `place_caret`, `Ui::clipboard`/`set_clipboard`), kit TextField, controls.gp screen Fields, scripts/window_input_test.py (render.yml), dashboard `GP_WATCH`
- Next step uses: `field`, `run_with(target, event, value)`; window_input_test.py as the pattern for real-window checks
- Run: `xvfb-run -a python3 scripts/window_input_test.py` (after `cargo build --release -p glidepane --example dashboard`)
- Measured: window input test 8/8 passed (this container, Xvfb); latency not measured
- Decision: field is controlled (shows its bound text; `on change` stores it); `event.value` also for fields (D-031); internal clipboard
- Open: no caret blink, no `kind: number`, no system clipboard or IME; error text fades in only from the next frame

### 03a-display — done (0a723e7)
- What exists: language: `repeat item, i in`, `list[i]` (ExprKind::Index), `delay` (Effect::Delay, Timing::Tween.delay), `loop(ms)` (Env.clock), changing-list repeat slots (Value::Item, `#count`), `if` frees layout space (Style.gone), `input: true` hoverable; kit/display.gp (ProgressBar, Gauge, Sparkline, Badge, Card, Tabs, ListRow, List); examples/ui/display.gp; tests/display.rs (8 snapshots)
- Next step uses: `repeat item, i`, `delay`, `input: true`; display.gp as the screen for the 03c bench
- Run: `cargo test -p glidepane --test display`
- Measured: —
- Decision: D-033 (03 split in 03a/b/c; repeat slots by position, min 32, max 1000; false `if` frees layout space)
- Open: Badge pop not done (no "value changed" trigger); Slider min/max/step and TextField kind still open; snapshots checked by pixel counts, not looked at

### 03b-overlays — done (8f77223)
- What exists: `layer: overlay` (per-screen overlay group raised last, `Target.overlay` hit first), `on outside` (Zone: element box + its overlays), builtin `root`, `find(list, v)`, `Scene::raise`; kit/overlay.gp (Dialog, Toast, Dropdown), Tooltip + IconButton `tip` in kit/input.gp; examples/ui/overlays.gp; tests/overlays.rs (5 snapshots)
- Next step uses: overlay group per screen; `on outside`; ScrollView should clip normal children but not overlays
- Run: `cargo test -p glidepane --test overlays`
- Measured: —
- Decision: overlays keep their parents' `if` conditions but not their transforms or fades; tooltip/toast timeouts are the app's
- Open: Toast `seconds` (auto-dismiss) not in the language; Dialog has no Escape; nothing looked at (pixel counts only)

### 03c-scroll-bench — done (9c40916)
- What exists: element `scroll` (ScrollState, Drag, Ui::wheel, Ui::scroll_offset; Layout::set_scroll/replace/content; Target.clips), Transition::Push/Pop, kit PageHeader, examples/ui/scrolling.gp, tests/scrolling.rs; examples/kit_bench.rs + kitbench.gp (render.yml)
- Next step uses: kit files examples/ui/kit/{input,display,overlay}.gp and theme.gp tokens (themes in 04)
- Run: `cargo run --release -p glidepane --example kit_bench -- --bench 600`
- Measured: kit screen vs dashboard, ui_frame p99 0.27 / 0.18 ms, CPU render p99 4.2 / 0.6 ms (CI x86_64); GPU on CI software Vulkan only (results/2026-12-10-kit-bench-*.json)
- Decision: page stack = Rust Transition::Push/Pop (no new syntax); offset placed in the layout so drawing and input agree
- Open: no overscroll bounce; kit p99 render is the busy band over a larger area; nothing looked at (pixel counts only)

### 04-themes — done (baa9002)
- What exists: tokens are signals (value::Tokens); Ui::set_theme(name, ms), Ui::themes, Ui::theme (ThemeAnim: colours linear, others at once; screen fill follows); `animate x: $token` allowed; 0 ms tween = no motion; theme.gp: dark, light, contrast (23 tokens); kit uses colour/radius/gap/pad/type/motion tokens; examples/ui/gallery.gp; tests/themes.rs (3 snapshots, switch tests); GP_THEME and `emit next_theme` in the gp_dashboard example
- Next step uses: Ui::load + set_theme (keep the theme across a reload); Loader file list for watching
- Run: `cargo test -p glidepane --test themes`
- Measured: — (switch cost not measured)
- Decision: D-034 (theme switch is host API, no language statement; animated props snap while tokens change)
- Open: theme chosen from .gp not possible; Gauge/List motion and focus-ring radii stay literal; snapshots checked by pixel counts only

### 05-hot-reload — done (e057d1b)
- What exists: ui/reload.rs (Watch: mtime+size of Program.paths; Ui::files_changed, Ui::reload(now) -> Reloaded {ms, kept, files}); keeps in/out of same type, built screens, current screen, theme, callbacks; errors keep the old UI; gp_dashboard polls every 250 ms and prints {"reload":..}; fix: callbacks ran again for untaken events (Ui.dispatched); tests/reload.rs, scripts/window_reload_test.py (render.yml), examples/reload_bench.rs
- Next step uses: Program.paths, Loader errors (errors_json) for lint output; Ui::counts for the scene dump
- Run: `cargo run --release -p glidepane --example reload_bench -- 200`
- Measured: reload median/p99 dashboard 2.2/3.7 ms, gallery 3.9/7.7 ms; with full CPU render 4.2/6.9 and 7.7/13.5 ms (Xeon 2.1 GHz, results/2026-12-10-reload-x86_64.json); window test 7/7 under Xvfb
- Decision: D-035 (std polling, no watcher crate; whole-UI rebuild)
- Open: prop values, focus and scroll offsets reset on reload; a changed screen size changes the scene size (window not resized)

### 06a-scene-dump — done (a67fbc9)
- What exists: ui/dump.rs (Ui::dump, Ui::dump_screen(name) -> Option<String>, value_json); LBind.parent/comp; `dashboard --gp F --dump out.json|- [--at MS]`; tests/dump.rs (golden snapshots/dump_controls.json, input/theme/if)
- Next step uses: lbinds (el, props, frame, gone, comp), targets, value_json; lints can walk the same tree and report element ids and boxes
- Run: `cargo run -p glidepane --example dashboard -- --gp examples/ui/controls.gp --dump -`
- Measured: — (dump time not measured)
- Decision: D-036 (06 split into 06a dump / 06b lints; hidden elements only counted; boxes are layout boxes before group transforms)
- Open: no `glidepane` CLI yet (07); enter/slide transforms not in boxes

### 06b-lints — done (02feea8)
- What exists: ui/lint.rs (Ui::lint, Ui::lint_screen -> Option<Vec<Lint>>, lints_json, contrast(); rules text-fit, contrast, target-size, off-screen, unused); LBind.overlay; `dashboard --gp F --lint` (exit 1 on lints); tests/lint.rs + tests/lint/*_bad.gp / *_ok.gp
- Next step uses: Ui::dump, Ui::lint + lints_json, Ui::reload, set_theme for the MCP tools and the `glidepane` command
- Run: `cargo test -p glidepane --test lint`
- Measured: — (lint time not measured)
- Decision: D-037 (WCAG AA numbers, 24 px targets, disabled exempt, clipped content exempt; dashboard and kit.gp linted in dark only, kit screens in all themes)
- Open: contrast ignores opacity, shadows, images and paths below text; lints see the current state only (hover/open states need input first)

## Phase 2 table (closed 2026-12-12, gate passed, D-041)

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

## Phase 2 last handoff notes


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

### 08-docs — done (afda4d3)
- What exists: docs/guide (getting-started, kit, motion, tools); examples/guide/*.gp + examples/guide_app.rs; built-in kit `use "@kit"` (Loader::with_builtin, ui::KIT, ui::loader_for); tests/docs.rs (blocks = files, guide examples load/lint/render to snapshots/guide_*.png, links exist, @kit closed); README rewritten
- Next step uses: README "Measured" table, results/, docs/guide for the gate check of "a newcomer builds a screen from the docs"
- Run: `cargo test -p glidepane --test docs`
- Measured: — (docs only)
- Decision: D-039 (kit built into the binary as `@kit`; every gp/rust doc block is a file checked by tests)
- Open: ui-language-v0.md fragments are covered by the existing parse test, not the file rule; kit-v0.md is the design doc (kept)

### 09-gate — gate passed, decision pending (74322ec)
- What exists: scripts/gate_phase2.py (KIT map: component -> example, snapshots, test; lint sweep; scripted MCP session; window bench with peak RSS; reload bench), render.yml step; results/2026-12-11-gate-phase2-{x86_64,ci}.json; dev/steps/phase-3/ (proposal); report dev/reports/2026-12-11-phase-2-final.md
- Next step uses: the user's answers (go/stop, kit name, Phase 3 scope) -> DECISIONS, then phase-3/01
- Run: `xvfb-run -a python3 scripts/gate_phase2.py --no-tests`
- Measured: CI x86_64/arm64: kit window frame p99 0.18/0.14 ms, peak RSS 23.3/21.6 MB; reload p99 4.2/3.4 ms; MCP session 17/13 ms
- Decision: D-040 (gate counts display-only components by a state/motion test; kit docs show real-component snapshots)
- Open: no board, touch or DRM/KMS numbers (Phase 3)

### 02-drm-kms — done (df84f74)
- What exists: kms.rs (Rotation, place, blit, grab; Linux: run(&mut Ui, &Options) -> JSON line; dumb buffers, vblank flips, damage per buffer, CRTC restore, SIGINT/SIGTERM); `glidepane run FILE [--device --mode --rotate --frames --seconds --grab]`; scripts/kms_test.py; .github/workflows/kms.yml (vkms, x86_64 + arm64)
- Next step uses: the present loop in kms.rs (input goes where `ui.frame` is called); Ui::pointer/key
- Run: `sudo python3 scripts/kms_test.py` (needs /dev/dri; CI loads vkms)
- Measured: superseded — that run may have used the runner's own card, not vkms; see 03
- Decision: D-043 (drm crate; CPU dumb buffers, no GPU path; screen keeps its .gp size, centred, software rotation)
- Open: no scaling to the mode; not on a real board yet; GPU (GBM/EGL) only if 06 needs it

### 01-scope — done
- What exists: D-042 (boards Pi 4/5, i.MX 8M, RK3566/3568, x86_64 PC; DRM/KMS first; Yocto layer only); dev/steps/phase-3/ updated (integration step dropped, gate is 07)
- Next step uses: crates/glidepane/examples/dashboard/window.rs present path; Ui::frame damage rects
- Run: —
- Measured: —
- Decision: D-041 (continue; kit name open until Phase 4), D-042 (scope)

### 03-touch — done (6f5545c; test fixes fa71842, 59e3721)
- What exists: input.rs (Decoder: MT protocol B / single touch / keys -> Action; key_name; Mapping panel->screen; Linux Devices::open/poll, EVIOCGRAB); kms.rs applies input each frame and while idle, prints {"event":..}, final line has "values"; `run --input --no-input --touch-rotate`; scripts/touch_test.py (uinput) in kms.yml
- Next step uses: `glidepane run` as the device binary; kms.yml for arm64 builds
- Run: `sudo python3 scripts/touch_test.py` (needs /dev/uinput, /dev/dri)
- Measured: vkms (driver checked) x86_64/arm64: interval p99 16.70/16.75 ms, render p99 0.12/0.13 ms, copy p99 0.15/0.32 ms, first frame 21.5/22.3 ms after load (results/2026-12-12-kms-vkms-ci.json)
- Decision: D-044 (evdev read directly, no libinput; first finger = pointer; devices grabbed; tests pick vkms by device name)
- Open: no mouse/wheel on KMS; no hot-plug of input devices; no multi-finger gestures; input latency not measured

## Phase 3 table (closed 2026-12-11, gate passed, D-049)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | done | df84f74 |
| [03-touch](steps/phase-3/03-touch.md) | done | 6f5545c |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | done | e250046 |
| [05-yocto](steps/phase-3/05-yocto.md) | done | e22975b |
| [06-device-measure](steps/phase-3/06-device-measure.md) | deferred by the user to phase-4/06 (D-048); script ready | b2fb948 |
| [07-gate](steps/phase-3/07-gate.md) | done, gate passed; user chose to continue | dc77f96 |

### 04-arm64-release — done (e250046)
- What exists: .github/workflows/release.yml (build in rust:1-bullseye, package glidepane-linux-<arch>.tar.gz with fonts/ + licences + 2 examples, run on debian:11-slim, measure); scripts/startup.py; scripts/release_profiles.py; profiles release-s/-z; Fonts::inter() looks in `fonts/` beside the exe
- Next step uses: the bullseye build command and the tarball layout for the Yocto recipe
- Run: `python3 scripts/startup.py --bin target/release/glidepane [--device /dev/dri/cardN]`
- Measured: CI x86_64/aarch64: binary 5.0/3.9 MB (archive 3.3/3.0 MB); exec 0.6/1.0 ms; render gallery 18.3/22.7 ms; process start to first KMS frame 15.9/15.9 ms (results/2026-12-12-release-ci.json); profiles (x86_64 VM): opt 3/s/z = 5.0/3.9/3.7 MB, gallery render 22/42/46 ms (results/2026-12-12-release-profiles-x86_64.json); musl static: kit render p99 +28 % (not kept)
- Decision: D-045 (opt-level 3; glibc 2.31 dynamic build, not musl; fonts shipped beside the binary)
- Open: no signed/published releases (Phase 4); armv7 not built

### 05-yocto — done (e22975b; CI fixes 9cb0262, 56278d6)
- What exists: yocto/meta-glidepane (glidepane_git.bb cargo class, skipped below Rust 1.85; glidepane-bin from GLIDEPANE_ARCHIVE, RPROVIDES glidepane; fonts-inter_4.1.bb; glidepane-demo: app.gp + glidepane-app.service); scripts/yocto_crates.py (writes glidepane-crates.inc, --check, --srcrev); .github/workflows/yocto.yml
- Next step uses: `IMAGE_INSTALL:append = " glidepane-demo"` on the user's board image; the release tarball for glidepane-bin
- Run: `python3 scripts/yocto_crates.py --check`
- Measured: CI run 48789680826: scarthgap parse ok (glidepane skipped, demo graph resolves via glidepane-bin); whinlatter parse + `-c fetch` of git, 394 crates and Inter ok, demo graph 1181 tasks resolves. Image build: not measured
- Decision: D-046
- Open: no full bitbake build (too big for a hosted runner) -> step 06 on the user's build machine; SRCREV must be bumped by hand (yocto_crates.py --srcrev)

### 07-gate — done, gate passed (dc77f96; CI fix 8d355ae)
- What exists: scripts/gate_phase3.py (run in kms.yml on vkms + uinput); dev/steps/phase-4/ (draft, 8 steps); scripts/device_bench.py; armv7 release job (17e7e7f)
- Next step uses: the user's decision; then phase-4/01-scope
- Run: `python3 scripts/gate_phase3.py --out gate.json` (needs sudo, /dev/dri, /dev/uinput)
- Measured: CI run 48805550550 x86_64/arm64: all 5 gate rows met; binary 5.0/3.9 MB; first KMS frame from process start 16.0/15.8 ms; kit interval p99 16.70/17.30 ms; dashboard render median 0.19/0.24 ms (results/2026-12-11-gate-phase3-ci.json). Boards: not measured
- Decision: D-047 (armv7 archive), D-048 (board numbers deferred to phase-4/06)
- Open: real boards, full Yocto image build, touch latency

### 01a-input-hardening — done (be27be0)
- What exists: limits for hostile .gp/MCP input: runtime element budget + screen size limit (ui/mod.rs `budget`, `check_built`, MAX_BUILT/MAX_SIDE/MAX_PIXELS); string cap (value.rs `capped`); memoized params/defaults (value.rs `memo`); linear cycle check + depth guard (loader.rs `cycle`, `Expander::fill`); non-literal repeats counted as 1000 (`RUNTIME_REPEAT`); finite literals (lexer); NaN-safe clamp, bounded arc; MCP: byte-capped lines, non-UTF-8 and panics answered (mcp.rs `serve`); same error for missing/outside paths (`loader::lexical`); regular files only, read through take(); grid cell cap
- Next step uses: crates/glidepane/tests/hostile.rs pattern (run the binary, exit 0/1 within a time limit)
- Run: `cargo test --release -q -p glidepane --test hostile`
- Measured: x86_64 VM: every review case refused or drawn in < 0.1 s; panic=unwind binary 5,273,376 B vs 5,021,232 B (+5 %); gallery render 24.5 ms median of 5 (was ~22)
- Decision: D-052 (release profile panic = "unwind")

### 01b-device-fixes — done (61931a6)
- What exists: input.rs (Decoder: SYN_DROPPED resync, per-slot positions `slots`/`shown`, `with_slot`, `gone`; Devices: INPUT_PROP_DIRECT for scanned touch, ENODEV drop, logged grab/EACCES/no devices, `fds`); kms.rs (`Format` Xrgb8888/Xbgr8888/Rgb565 with `blit`/`grab`, `pick_format` from plane formats, `Planar` + add_planar_framebuffer, `Restore` guard, `catch_signals` sigaction no SA_RESTART + SIGHUP/SIGQUIT, `say` ignores EPIPE, poll-based vblank wait with 1 s timeout, page-flip fallback, Ctrl+C stops, --mode over all connectors, free CRTC preferred); touch_test.py Ctrl+C check
- Next step uses: nothing new
- Run: `sudo python3 scripts/touch_test.py` (vkms + uinput)
- Measured: CI kms run (x86_64/arm64): all kms/touch checks ok; Ctrl+C stops in 0.05/0.07 s; kit interval p99 16.85/17.05 ms
- Open: idle loop still wakes every 16 ms (needs a next-deadline API in Ui); RGB565/XBGR8888 paths tested only headlessly (vkms offers XRGB8888)

### 01c-runtime-fixes — done (4ea9a28)
- What exists: wrapped text drawn with its lines, BreakWord for long words, `NodeKind::Text.lines` for bounds; `Ui.repaint` after reload; `show(None)` stops transitions (`Animator::stop`), drops focus/drag; scroll re-clamp in `layout_pass`, `HOLD_MS` no-fling; `Ui::at(now)` (kms.rs calls it); `Spring::sane` + NaN/gap guards; checker: spring ranges, no `animate` on in/out, base-element events on components; `Fonts::carets` + grapheme `Edit::with_stops`; blur spread in `Prep::commands`; `Loader::load_seen` + `Watch::touch(tried)`
- Next step uses: nothing new
- Run: `cargo test -p glidepane --test runtime`
- Measured: x86_64 VM: release binary 5,317,376 B (+44 KB); click in a 2000-char field: not measured in release (debug test: 3 clicks < 1 s)
- Decision: none lasting
- Open: idle KMS loop still wakes every 16 ms (01b)

### 01d-package-fixes — done (9c4ec4b; CI fixes 626a596, 720f8a2)
- What exists: kit in crates/glidepane/kit/ (`KIT`, examples use `@kit/...`); 0.1.0, publishable crates with `include`, internal deps `=0.1.0`, caret versions; rust-version 1.96; .cargo/config.toml GLIDEPANE_SNAPSHOT_ROOT; main.rs `Fail::Usage` (exit 2) / `Fail::Run` (exit 1), `check_args`, `-V`; ci.yml msrv + package jobs; yocto gate 1.96 (master), PV 0.1.0+git
- Next step uses: `cargo package --locked --workspace --exclude render-spike` (all 5 crates build from their packages)
- Run: `cargo +1.96 check --locked --workspace --exclude render-spike --all-targets`
- Measured: x86_64 VM: workspace checks with Rust 1.96; packages 9-102 KB (.crate)
- Decision: D-053 (Rust 1.96, Yocto master; replaces D-046), D-054 (kit in crate), D-055 (no exact pins), D-056 (snapshot root)
- Open: wrynose not parsed in CI (scarthgap, whinlatter, master are; master needs LAYERNAME, no LAYERDEPENDS); glidepane-bin still without armv7 (§D 14)

### 01e-keyboard — done (f18565c)
- What exists: `Stmt::Key` (`key expr`; parser keeps `key = ..`), `keep_focus` (schema COMMON, `Target.keep_focus`, `Ui::keeps_focus`), `Ui::send_key` (key() = send_key + dispatch), `Ui.typed` delivered first in `dispatch` (keys sent during delivery dropped); kit/input.gp `KeyCap`, `Keypad`, `Keyboard` (en, tr, shift, 123 page); examples/guide/kit-keyboard.gp; tests/keyboard.rs (3); schema_json `statements`
- Next step uses: `KeyCap`-style components built from kit tokens; `at(ui, label, nth)` in tests/keyboard.rs finds elements by text from the dump
- Run: `cargo test -p glidepane --test keyboard`
- Measured: x86_64 VM: release binary 5,316,960 B (no change worth noting); 136 tests
- Decision: D-057 (launch postponed for 01e-01g)
- Open: key repeat on hold, auto-show while a field is focused (screens use `if`)

### 01f-charts-table — done (ff4999a)
- What exists: value.rs `plot(values, w, h, lo, hi)` (plot/plot_area 3..5 args, non-finite values left out); kit/display.gp `TrendChart` (4 series, 5 y labels, 7 x labels, legend, 4 limits) and `Table` (8 columns, 100 rows via literal `repeat` + `if`, x1..x7 props, scroll, `select`); examples/guide/kit-data.gp; tests/data.rs (3); ci.yml package job drops ~/.cargo/registry/src/*/glidepane* (929040c)
- Next step uses: literal `repeat N` + `if i < len(list)` for lists from the app (nested repeats over app lists exceed the 20000 load limit)
- Run: `cargo test -p glidepane --test data`
- Measured: x86_64 VM: release binary 5,323,008 B (+6 KB); 139 tests
- Decision: none lasting
- Open: Table rows not focusable (no arrow keys); local `cargo package` needs `cargo clean -p glidepane-lang ...` after a language change (stale registry build)

### 01g-hmi-controls — done (3e3fde2)
- What exists: kit/input.gp `StepButton`, `Stepper` (keys, Home/End), `TimePicker` (minutes since midnight), `DatePicker` (yyyymmdd; dim/leap props), `SideNav` (12 items, focusable rows); kit/display.gp `Spinner` (`rotate: loop(900ms) * 360deg`), `StatusLamp`, `AlarmBanner` (overlay), `AlarmList` (50 rows); examples/guide/kit-hmi.gp; tests/hmi.rs (5); kit 32 components
- Next step uses: nothing new; README and docs list the kit (04/05 rewrite them)
- Run: `cargo test -p glidepane --test hmi`
- Measured: x86_64 VM: release binary 5,334,656 B (+12 KB); 144 tests
- Decision: none lasting
- Open: no picture of the kit-hmi/kit-data screens was looked at (image budget); layout checked from the scene dump and pixel probes only

### 01h-scaling — done (de660c1)
- What exists: `Scene::set_root`; `Ui::size/scale/set_scale/fills/set_display` (logical size; `size: fill`); session `load` takes `display`, `scale`; CLI `--display WxH`, `render --scale K`, `run --scale auto|fit|K` (`kms::Scale`, `kms::choose_scale`, `kms::turned`); examples/guide/fill.gp; tests/scaling.rs (3); kms_test.py: turned screen shrunk, fill screen on vkms
- Next step uses: `ui.size()` (screen units) vs `ui.scene().width` (pixels); pointer input in screen units
- Run: `cargo test -p glidepane --test scaling`
- Measured: x86_64 VM: release binary 5,357,072 B; 147 tests; at scale 2 < 1 % of pixels differ from the 1x picture (2x2 average, tol 40)
- Open: vkms checks run only in CI (kms.yml); no display on this VM

### 01i-image-surface — done (e4d967d)
- What exists: `image` drawn at last (ui/mod.rs `El::Image` in `paint`, natural size in layout); ui/images.rs (`Images`: files inside allowed folders, app images with a version signal each); `Ui::set_image(name, Pixmap)`; `Pixmap::decode_image` (PNG any type, JPEG via zune-jpeg, size checked before allocation); MCP tool `image`; lint `image`; render caches evict replaced images (CPU, GPU)
- Next step uses: examples/guide/image.gp, examples/image_bench.rs (also in render.yml)
- Run: `cargo test -p glidepane --test images`
- Measured: x86_64 VM 4 vCPU: 640x480 app image per frame: set_image+frame 0.005 ms median, CPU draw 1.21 ms median / 2.80 ms p99 (1:1), 0.92 / 1.14 ms (shrunk to 320x240) (results/2026-12-12-image-update-x86_64.json); release binary 5,570,736 B (+213,664 B, JPEG decoder); 151 tests
- Decision: D-059 (`@name`, paths relative to the element's file, zune-jpeg, limits)
- Open: image files are not hot-reloaded when they change; the image screens not looked at (image budget)

### 01j-buttons-icons — done (42fce72)
- What exists: crates/glidepane-lang/src/icons.rs (`ICONS`, `icon(name)`; 89 Lucide icons, LICENSE-lucide; scripts/lucide_icons.py regenerates, fixes leading relative `m`); `icon("name")` function with load-time name check; kit `Icon { name }`, `Button` (`icon`, `large`, kind "danger"), `HoldButton` (`time`, `confirm`), `Segmented` (`items`, `icons`, `select`), `TileButton`; `on hold` + `hold:` (ui/mod.rs `hold_check` in `frame`); `animate p: <duration param>`
- Next step uses: examples/guide/kit-buttons.gp as the reference for app screens; tests/buttons.rs shows how to drive a hold (pointer down, frames, release)
- Run: `cargo test -p glidepane --test buttons`
- Measured: x86_64 VM: release binary 5,598,128 B (+27,392 B); 155 tests
- Decision: Button size is `large: bool` (a `size` parameter would clash with the element's `size`); kind "danger" added
- Open: HoldButton cannot be held from the keyboard (Enter clicks); new screens not looked at (image budget)

### 01k-app-pump — done (6372d83)
- What exists: `Ui::every(ms, f)` (ui/mod.rs `run_timers` in `frame`, moved over reloads); examples/apps/pump/pump.gp; crates/glidepane/examples/apps/ (main.rs: runner `apps NAME [--png OUT --at MS | --kms]`, window.rs: winit + softbuffer, pump.rs: simulation with `setup`/`setup_shared`); tests/app_pump.rs (`App` helper: run, find by text, tap, hold); docs/guide/examples.md
- Next step uses: add `mod kiosk;` and a match arm in examples/apps/main.rs `app()`; copy the `App` test helper; event values reach the app through `out` values set by the screen before `emit`
- Run: `cargo run -p glidepane --example apps -- pump` (window) or `cargo test -p glidepane --test app_pump`
- Measured: x86_64 VM: 159 tests; release binary 5,599,152 B (library change only); window ran 6 s under Xvfb without errors
- Decision: example app logic only through `Ui::on` + `Ui::every`, so every runner and the tests share it
- Open: `Ui::on` callbacks get no event value (read an `out` instead); the pump screen not looked at (image budget)

### 01l-app-kiosk — done (1718fbe)
- What exists: examples/apps/kiosk/kiosk.gp (1024x600, `out page` menu/detail/brewing/done/error, drink JPEGs drawn for the example); examples/apps/kiosk.rs (`Kiosk`: stock, water tank, brew; `setup_shared`); "kiosk" in examples/apps/main.rs; tests/app_kiosk.rs (4 tests, 6 snapshots)
- Next step uses: the same pattern; idle timeouts by comparing the screen's `out` values each tick (`Kiosk::choices`)
- Run: `cargo run -p glidepane --example apps -- kiosk --png /tmp/k.png --at 2000`
- Measured: 163 tests; the kiosk window ran 5 s under Xvfb without errors
- Open: kiosk screens not looked at (image budget); pixel probes show the pictures drawn
