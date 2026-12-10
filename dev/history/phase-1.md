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

