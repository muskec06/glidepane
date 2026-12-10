# 01 — Component kit design

**Goal:** The list of about 20 components, their look and their `.gp` API,
agreed before any code.

**Read:** dev/PROJECT.md §3 and §9 (grep), docs/ui-language-v0.md,
examples/ui/dashboard.gp, bench/animations/glidepane.gp.

**Do**
- docs/kit-v0.md: each component with purpose, `.gp` usage, properties,
  events, states (hover, pressed, disabled, focus) and motion; one
  reference picture each (headless PNG from a mock-up `.gp` file).
- Cover at least: button, icon button, toggle, checkbox, radio, slider,
  progress bar, gauge, sparkline/chart, text field (single line), list,
  tabs, dialog, toast, card, badge, tooltip, dropdown, scroll view, page
  stack.
- Known gaps from Phase 1 to settle here: hidden elements keep layout space;
  enter/leave on `repeat` items; keyframes/sequence/stagger syntax in `.gp`
  (D-025) from real component needs.
- STOP: the user approves the list and any language change.

**Done when:** doc and pictures committed; user approved.
**Out of scope:** implementing components.
