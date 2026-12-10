# 06 — Scene dump and lints

**Goal:** Tools that let a person or an agent check a screen without looking.

**Read:** crates/glidepane-core/src/scene.rs, crates/glidepane-lang/src/check.rs.

**Do**
- Scene dump: JSON of the element tree with layout boxes, resolved values
  and bindings (CLI flag and Rust API).
- Lints: text that does not fit, contrast below WCAG AA, touch targets under
  a minimum size, elements outside the screen, unused properties.
- Each lint has a failing and a passing test file.

**Done when:** check clean; lints run on all examples without false alarms.
**Out of scope:** an editor plugin.
