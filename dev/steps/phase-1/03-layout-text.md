# 03 — Layout and text measurement

**Goal:** Positions come from layout, not from code.

**Read:** docs/ui-language-v0.md (row/column/grid/stack), crates/glidepane-render/src/text.rs.

**Do**
- taffy (licence check) behind a small layout module; row, column, grid,
  stack, padding, gap, alignment, fixed and flexible sizes.
- Text measured with parley (replaces `value_width` in demo.rs); text
  wrapping and ellipsis.
- Relayout only for dirty subtrees; layout time per frame measured.
- Snapshot tests: one per container, one for wrapped and ellipsized text.

**Done when:** check clean; layout of the dashboard tree < 0.2 ms on CI
(measured, results/).
**Out of scope:** bindings, animation.
