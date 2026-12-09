# 03 — Renderer spike

**Goal:** Choose the CPU and GPU rendering crates by measurement.

**Do**
- Draw the reference dashboard as hard-coded draw calls (no scene yet) with
  each candidate pair from PROJECT.md §6: rounded rects, strokes, arcs,
  gradient-filled path, text in Inter.
- Measure per candidate: full-frame time (median, p99), binary size, memory,
  first frame; CPU path headless, GPU path under Xvfb (llvmpipe) — and note
  what that does and does not say about a real GPU.
- Compare CPU and GPU output images (max and mean pixel difference).
- Choose; record in DECISIONS.md with the numbers.

**Done when:** results/<date>-render-<name>.json for every candidate; decision.
**Out of scope:** UI language, animation.
