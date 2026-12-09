# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/06c-page-transition

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | done | ccb0b2b |
| [04a-bindings-events](steps/phase-1/04-bindings-events.md) | done | 63b0cf7 |
| [04b-window-input](steps/phase-1/04-bindings-events.md) | done | 1b5f29b |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | done | 9c61643 |
| [06a-language-animation](steps/phase-1/06-animation-effects.md) | done | 4508b27 |
| [06b-motion-effects](steps/phase-1/06-animation-effects.md) | done | 356eb21 |
| [06c-page-transition](steps/phase-1/06-animation-effects.md) | pending | |
| [07-reference-animations](steps/phase-1/07-reference-animations.md) | pending | |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 06b-motion-effects — done (356eb21)
- What exists: core anim `Animator::keyframes / sequence(&[Step]) / stagger / tween_after` (`Motion::Keys`); scene `NodeKind::Shadow{rect, blur, color}`, `Group.blur`; prep `Cmd::Shadow`, `Cmd::Push.blur` (vello `fill_blurred_rounded_rect`, `gaussian_blur` filter layer, both paths); ui rect `shadow`, group `blur`; tests/common (motion_core, effects), tests/motion.rs, gpu.rs
- Next step uses: one `Ui` holding two screens (screen root = scene group), `Animator::tween` on a per-screen position/opacity signal (06c)
- Run: `cargo test -p glidepane --test motion` (GPU: `--features gpu --test gpu`)
- Measured: nothing timed; GPU = CPU snapshots within CROSS_RENDERER (local lavapipe, CI)
- Decision: D-024 (06c split off; shadow/blur on both paths; group `blur` added to the language; CSS blur radii)
- Open: keyframes/sequence/stagger are Rust API only — a `.gp` syntax for them is a language change for the user to approve; blur cost not measured

### 06a-language-animation — done (4508b27)
- What exists: ui/mod.rs `Anim` (flatten/same_shape/unflatten: every number of a value on its own Animator signal), `animated_props` (element `animate`), `group` (scene group: opacity/rotate/scale/origin/clip + presence), `Presence` + `presence_pass` (enter/leave fade/slide/scale, CSS ease-out); lexer `!`; examples/ui/motion.gp; tests ui.rs (numbers + snapshots motion_t0000/0100/0250/1000), gpu.rs (same snapshots on the GPU)
- Next step uses: `Animator` (core) for keyframes/sequence/stagger; `Scene` group node for shadow/blur; motion.gp pattern for new snapshots
- Run: `cargo test -p glidepane --test ui motion` (GPU: `--features gpu --test gpu`)
- Measured (CI, gp_dashboard 600 frames): damage 17.0% (was 16.5%: gauge tone now animates 300 ms as written); `Ui::frame` median 0.029 / 0.043 ms, render 0.16 / 0.20 ms (x86_64 / arm64)
- Decision: D-023 (06 split; animation of composite values per number)
- Open: enter/leave do not play at build or for repeat items (repeat is static); a hidden element still takes layout space; snapshots not looked at (guarded by pixel checks)
