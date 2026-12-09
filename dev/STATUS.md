# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/06-animation-effects

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | done | ccb0b2b |
| [04a-bindings-events](steps/phase-1/04-bindings-events.md) | done | 63b0cf7 |
| [04b-window-input](steps/phase-1/04-bindings-events.md) | done | 1b5f29b |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | done | 9c61643 |
| [06-animation-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 05-dashboard-gp — done (9c61643)
- What exists: examples/dashboard runs examples/ui/dashboard.gp in every mode (`--rust` = demo.rs, `--gp FILE`); gp.rs `Screen::from_args`, `Screen::advance(Option<now>)`; tests/ui.rs .gp = Rust within CROSS_RENDERER (1.0% px); bench.py glidepane-rust-* + `gp_vs_rust`; `count_gp_lines.py --files`
- Next step uses: `Ui` prop animation (numbers only) → colours, element `animate`, enter/leave (06)
- Run: `cargo run --release -p glidepane --example dashboard -- --bench 600` (add `--rust` for the Rust screen)
- Measured (CI, gp/rust): window x86 first frame 20.7/19.2 ms (1.08), RSS 22.0/21.4 MB, CPU 3.3/3.0 % (1.10), frame 0.377/0.348 ms (1.08); GPU all ≤1.01; headless dirty frame 0.116/0.112 ms x86, 0.226/0.207 arm (1.09); code: .gp 89 + glue 110 = 199 vs Slint 408 lines (0.49x) (results/2026-12-09-dashboard-gp-vs-rust.json, -dashboard-code.json)
- Decision: bench entries glidepane-cpu/-gpu now measure the .gp screen (same flags); the Rust screen stays as glidepane-rust-*
- Open: CPU % ratio exactly at the 10% bound (0.3 points of one core); with window.rs + main.rs counted the ratio is 1.48x (no window library yet)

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
