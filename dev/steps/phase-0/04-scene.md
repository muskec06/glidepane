# 04 — Retained scene, properties, clock

**Goal:** The engine core that everything else stands on.

**Do**
- Scene tree of typed nodes (rect, text, path, image, group with transform,
  clip, opacity); reactive properties with dependency tracking.
- Dirty-region tracking; the CPU renderer redraws only dirty regions.
- Deterministic animation clock; tween with easing and a spring; a property
  can be animated.
- Snapshot tests: static scene; animation frames at t = 0, 250, 500, 1000 ms.

**Done when:** check clean; dirty-region share and frame time for a moving
gauge in results/.
**Out of scope:** UI language, layout engine (positions are explicit here).
