# 04 — Bindings, app values and events

**Goal:** A loaded screen is live: values in, events out.

**Read:** docs/ui-language-v0.md (bindings, events), crates/glidepane-core/src/reactive.rs.

**Do**
- Expression evaluator for v0 bindings (arithmetic, comparison, string
  formatting, conditionals); bindings become scene bindings on the Store.
- Rust API: `ui.set("rpm", 0.7)`, `ui.on("toggle", |..| ..)`.
- Pointer input from winit: hit testing, `on click`, hover/pressed states.
- Tests: binding updates mark only their nodes dirty; a click test in the
  window under Xvfb (xdotool sends the click).

**Done when:** check clean; damage share of the dashboard equals the Rust-built one (±1%).
**Out of scope:** new components, hot reload.
