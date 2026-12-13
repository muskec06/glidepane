# 01m — Example app: EV charging station

**Goal:** A realistic, useful screen people can copy (D-060): EV charging station.

**Do**
- examples/apps/charger/: the screen(s) in .gp and a small Rust app
  (crates/glidepane/examples/) that feeds simulated data, reacts to the
  screen's events and runs with `glidepane`'s window or DRM/KMS path.
- The screen: cable and car state, charging progress, kWh, power, time, cost shown without prices of a real operator, stop with HoldButton, faults; 480 x 800 portrait.
- Kit components only (with 01j); what is missing goes to the handoff note,
  not into this step.
- Lint-free in the three themes; a scripted test drives the main flow
  (clicks, keys, values) and checks values and events; snapshots of the
  main states.

**Done when:** the scripted flow test and the snapshots pass in CI; the
example is listed in docs/guide (examples section) with its run command.
**Out of scope:** real device drivers, network, payment.
