# 01 — UI language v0: design

**Goal:** A written, small v0 of the UI language, before any parser code.

**Read:** dev/PROJECT.md §3 point 5 and §10 risk (1); bench/slint-dash/ui/dashboard.slint
and crates/glidepane/src/demo.rs (`reference_dashboard`) as the screen v0 must express.

**Do**
- docs/ui-language-v0.md: file structure, elements (at most 12: group, rect,
  text, path, image, row, column, grid, stack, repeat, if, component),
  properties, literals and units, bindings (expressions over properties and
  app values), events (`on click`), animations (`animate x { spring/tween }`),
  imports and themes (tokens). A grammar in EBNF.
- The reference dashboard written in the v0 syntax inside the document
  (not parsed yet); its line count next to the Slint file.
- Untrusted-input rules: no code execution, no network, file access only
  under the allowed folders, size and depth limits.
- What is explicitly not in v0 (list).

**Done when:** the document exists and the dashboard in v0 is shorter than
dashboard.slint; STOP for the user's review of the syntax and the file
extension (product decision; proposal: `.gp`).
**Out of scope:** parser, layout code.
