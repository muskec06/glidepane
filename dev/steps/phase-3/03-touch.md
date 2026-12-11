# 03 — Touch and keys from evdev

**Goal:** The kit works with a touch panel and keys, without a compositor.

**Do**
- Read evdev devices (multi-touch protocol B, keys); map touch to
  `Ui::pointer`, keys to `Ui::key`; calibration and rotation from options.
- Touch-friendly behaviour the kit needs: drag-to-scroll with momentum
  without click-through, press feedback without hover.
- Tests with a uinput virtual device (CI when the runner allows it).

**Done when:** scripted touch input drives the kit screens in a test.
**Out of scope:** multi-finger gestures (pinch, rotate).
