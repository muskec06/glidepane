# 01n — Example app: Thermostat and home panel

**Goal:** A realistic, useful screen people can copy (D-060): Thermostat and home panel.

**Do**
- examples/apps/thermostat/: the screen(s) in .gp and a small Rust app
  (crates/glidepane/examples/) that feeds simulated data, reacts to the
  screen's events and runs with `glidepane`'s window or DRM/KMS path.
- The screen: target temperature (big Stepper or arc), modes as Segmented, a weekly schedule with TimePicker, humidity and outdoor values; size: fill (800 x 480 and 1280 x 800).
- Kit components only (with 01j); what is missing goes to the handoff note,
  not into this step.
- Lint-free in the three themes; a scripted test drives the main flow
  (clicks, keys, values) and checks values and events; snapshots of the
  main states.

**Done when:** the scripted flow test and the snapshots pass in CI; the
example is listed in docs/guide (examples section) with its run command.
**Out of scope:** real device drivers, network, payment.
