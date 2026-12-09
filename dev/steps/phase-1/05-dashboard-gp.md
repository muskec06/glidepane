# 05 — Reference dashboard in the UI language

**Goal:** The baseline screen loaded from a file instead of Rust code.

**Read:** docs/ui-language-v0.md, crates/glidepane/src/demo.rs, examples/dashboard/.

**Do**
- examples/dashboard loads dashboard.gp (or the chosen extension); the Sim
  feeds app values through the Rust API.
- Snapshot equal to `reference_dashboard` (CROSS_RENDERER tolerance); bench.py
  entries unchanged (same binary flags).
- Line count of the file + Rust glue vs Slint's .slint + main.rs.

**Done when:** check clean; bench numbers within 10% of the Rust-built
dashboard (same CI run); code-size ratio in results/.
**Out of scope:** animation beyond what the dashboard uses.
