# 01f — Trend chart and table

**Goal:** The two data components an HMI screen needs most (D-057).

**Do**
- `TrendChart`: axes with labels, a grid, up to four series from the app
  (`list<float>` each, 0..1 or with `min`/`max`), a legend, an optional
  limit line; drawn with `plot`/`plot_area` paths.
- `Table`: a header and rows from the app (`list<list<string>>` or one list
  per column, whichever v0 allows without new list operations), fixed column
  widths, a selected row with `select` event, scrolling.
- Snapshots in three themes, input tests, guide entries, lint-free.

**Done when:** both components are in the kit with snapshot and input tests,
and a guide example shows them fed by `in` values.
**Out of scope:** zoom and pan, sorting, editing cells.
