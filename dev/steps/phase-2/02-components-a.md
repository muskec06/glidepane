# 02 — Components, part A (input)

**Goal:** The input components of the approved kit, written in `.gp` where
the language allows, with Rust only where it must.

**Read:** docs/kit-v0.md, crates/glidepane/src/ui/mod.rs (grep the parts
you touch).

**Do**
- Button, icon button, toggle, checkbox, radio, slider, text field
  (single line: caret, selection, keyboard input in the window).
- Each with all states, a snapshot per state, a headless input test
  (pointer and keys), and a real-window xdotool check under Xvfb for text
  input and slider drag.
- Split into 02a/02b if text input is too big.

**Done when:** check clean; snapshots and input tests for every component.
**Out of scope:** themes beyond the dark theme; accessibility API.
