# 06 — Animation engine and effects

**Goal:** Flutter-class motion primitives, deterministic.

**Read:** crates/glidepane-core/src/anim.rs, docs/ui-language-v0.md (animations).

**Do**
- Transitions on property change (tween/spring from the language),
  keyframes, sequences and staggers, enter/leave transitions for `if` and
  `repeat`, page transition between two screens.
- Effects the renderers support on both paths: drop shadow, blur (check
  vello_cpu/vello_gpu support first; if one path lacks it, record and
  decide in DECISIONS.md).
- Snapshot tests at fixed times for each primitive on CPU and GPU.

**Done when:** check clean; each primitive has a CPU and GPU snapshot.
**Out of scope:** shared-element transitions (Phase 2 unless cheap).
