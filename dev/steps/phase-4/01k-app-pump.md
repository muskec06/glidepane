# 01k — Example app: Industrial pump HMI

**Goal:** A realistic, useful screen people can copy (D-060): Industrial pump HMI.

**Do**
- examples/apps/pump/: the screen(s) in .gp and a small Rust app
  (crates/glidepane/examples/) that feeds simulated data, reacts to the
  screen's events and runs with `glidepane`'s window or DRM/KMS path.
- The screen: Start and Stop (Stop and reset as HoldButton), a setpoint typed on the Keypad, StatusLamps, a TrendChart of pressure and flow, an AlarmList with acknowledge, a confirm Dialog; 800 x 480 landscape.
- Kit components only (with 01j); what is missing goes to the handoff note,
  not into this step.
- Lint-free in the three themes; a scripted test drives the main flow
  (clicks, keys, values) and checks values and events; snapshots of the
  main states.

**Done when:** the scripted flow test and the snapshots pass in CI; the
example is listed in docs/guide (examples section) with its run command.
**Out of scope:** real device drivers, network, payment.
