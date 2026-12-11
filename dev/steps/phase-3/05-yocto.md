# 05 — Yocto layer

**Goal:** A board image can include a Glidepane app with one line.

**Do**
- `meta-glidepane`: recipe for the runtime and an example app (cargo
  class), fonts, a systemd unit that starts the app on DRM/KMS.
- Check the recipe in CI with a small build (or `bitbake -p` parse check if
  a full build does not fit the runner).

**Done when:** the recipe parses and builds in CI (or the user's build
machine, [DEVICE]).
**Out of scope:** the base image itself (scope in 01).
