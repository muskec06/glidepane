# 05 — Reference dashboard on the engine

**Goal:** The baseline screen, driven by the same simulation, on Glidepane.

**Do**
- examples/dashboard built with the Rust API of step 04 (no UI language yet).
- Same modes as bench/slint-dash: window (first frame, frame times), --png,
  --bench N; add it to bench/bench.py as a third (and fourth: CPU) entry.
- Snapshot test; compare its PNG with the Slint and Flutter screenshots
  (mean pixel difference reported, not asserted).

**Done when:** one results file with Slint, Flutter and Glidepane from the
same CI run.
**Out of scope:** more components.
