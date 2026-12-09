# 08 — Phase 1 gate

**Goal:** Decide whether the engine is good enough to build the kit on.

**Do**
- scripts/gate_phase1.py: dashboard from the UI language passes its
  snapshot on CPU and GPU; layout/bindings/animation tests pass; prints
  per animation: Glidepane frame time and memory vs Slint and Flutter
  (targets: within 2x Slint, below Flutter), and the code-size ratio of
  the dashboard (target: no more than Slint's).
- Report (Turkish) with the table and the side-by-side videos.
- Phase 2 step files from what was measured.
- STOP: the user watches the videos and decides (continue / change / stop).

**Done when:** gate script ran in CI; user decided.
