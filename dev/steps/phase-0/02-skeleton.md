# 02 — Repository skeleton

**Goal:** A workspace that builds, checks and runs the baseline in CI.

**Do**
- Cargo workspace: glidepane-core (scene, properties), glidepane-render
  (renderer traits), glidepane (facade), examples/.
- scripts/setup.sh, check.sh (fmt, clippy, test, licence check of
  dependencies), progress.py; CI on ubuntu x86_64 and arm64.
- CI job that builds and runs bench/ (Slint, Flutter) under Xvfb and uploads
  the JSON, so every later comparison is same-machine.
- Snapshot test harness (PNG diff with tolerance) with one trivial test.

**Done when:** check clean locally and in CI; baseline JSON from CI in results/.
**Out of scope:** real rendering.
