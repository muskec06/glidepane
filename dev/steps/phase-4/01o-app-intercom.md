# 01o — Example app: Intercom and home automation

**Goal:** A realistic, useful screen people can copy (D-060): Intercom and home automation.

**Do**
- examples/apps/intercom/: the screen(s) in .gp and a small Rust app
  (crates/glidepane/examples/) that feeds simulated data, reacts to the
  screen's events and runs with `glidepane`'s window or DRM/KMS path.
- The screen: a door camera as an app image (`image "@door"`, frames from the app), call, talk and open-door (HoldButton), rooms with lights, blinds and scenes (Toggle, Slider, Segmented), a call log; 1024 x 600.
- Kit components only (with 01j); what is missing goes to the handoff note,
  not into this step.
- Lint-free in the three themes; a scripted test drives the main flow
  (clicks, keys, values) and checks values and events; snapshots of the
  main states.

**Done when:** the scripted flow test and the snapshots pass in CI; the
example is listed in docs/guide (examples section) with its run command.
**Out of scope:** real device drivers, network, payment.
