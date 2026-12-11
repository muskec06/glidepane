# 05 — Docs pass

**Goal:** A new user goes from install to their own screen on a board
without asking.

**Do**
- One guide path: install → first screen → kit → on the board (DRM/KMS,
  touch, rotation, systemd unit, Yocto layer) → MCP with an agent.
- Troubleshooting: DRM master held by a compositor, no fonts, wrong touch
  rotation, unsupported pixel format.

**Done when:** every command in the docs runs in CI (as in Phase 2).
**Out of scope:** translations.
