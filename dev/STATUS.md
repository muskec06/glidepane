# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/06b-motion-effects

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | done | ccb0b2b |
| [04a-bindings-events](steps/phase-1/04-bindings-events.md) | done | 63b0cf7 |
| [04b-window-input](steps/phase-1/04-bindings-events.md) | done | 1b5f29b |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | done | 9c61643 |
| [06a-language-animation](steps/phase-1/06-animation-effects.md) | done | 4508b27 |
| [06b-motion-effects](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 06a-language-animation — done (4508b27)
- What exists: ui/mod.rs `Anim` (flatten/same_shape/unflatten: every number of a value on its own Animator signal), `animated_props` (element `animate`), `group` (scene group: opacity/rotate/scale/origin/clip + presence), `Presence` + `presence_pass` (enter/leave fade/slide/scale, CSS ease-out); lexer `!`; examples/ui/motion.gp; tests ui.rs (numbers + snapshots motion_t0000/0100/0250/1000), gpu.rs (same snapshots on the GPU)
- Next step uses: `Animator` (core) for keyframes/sequence/stagger; `Scene` group node for shadow/blur; motion.gp pattern for new snapshots
- Run: `cargo test -p glidepane --test ui motion` (GPU: `--features gpu --test gpu`)
- Measured (CI, gp_dashboard 600 frames): damage 17.0% (was 16.5%: gauge tone now animates 300 ms as written); `Ui::frame` median 0.029 / 0.043 ms, render 0.16 / 0.20 ms (x86_64 / arm64)
- Decision: D-023 (06 split; animation of composite values per number)
- Open: enter/leave do not play at build or for repeat items (repeat is static); a hidden element still takes layout space; snapshots not looked at (guarded by pixel checks)

### 05-dashboard-gp — done (9c61643)
- What exists: examples/dashboard runs examples/ui/dashboard.gp in every mode (`--rust` = demo.rs, `--gp FILE`); gp.rs `Screen::from_args`, `Screen::advance(Option<now>)`; tests/ui.rs .gp = Rust within CROSS_RENDERER (1.0% px); bench.py glidepane-rust-* + `gp_vs_rust`; `count_gp_lines.py --files`
- Next step uses: `Ui` prop animation (numbers only) → colours, element `animate`, enter/leave (06)
- Run: `cargo run --release -p glidepane --example dashboard -- --bench 600` (add `--rust` for the Rust screen)
- Measured (CI, gp/rust): window x86 first frame 20.7/19.2 ms (1.08), RSS 22.0/21.4 MB, CPU 3.3/3.0 % (1.10), frame 0.377/0.348 ms (1.08); GPU all ≤1.01; headless dirty frame 0.116/0.112 ms x86, 0.226/0.207 arm (1.09); code: .gp 89 + glue 110 = 199 vs Slint 408 lines (0.49x) (results/2026-12-09-dashboard-gp-vs-rust.json, -dashboard-code.json)
- Decision: bench entries glidepane-cpu/-gpu now measure the .gp screen (same flags); the Rust screen stays as glidepane-rust-*
- Open: CPU % ratio exactly at the 10% bound (0.3 points of one core); with window.rs + main.rs counted the ratio is 1.48x (no window library yet)
