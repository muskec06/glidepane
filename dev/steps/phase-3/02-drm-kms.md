# 02 — DRM/KMS output

**Goal:** A `.gp` screen on a display without X11 or Wayland.

**Read:** crates/glidepane/examples/dashboard/window.rs (present path).

**Do**
- An output backend on DRM/KMS dumb buffers (double buffered, page flip on
  vblank), drawn by the CPU renderer with damage regions.
- Mode selection (preferred mode, or `--mode WxH`), rotation 0/90/180/270.
- CI test on the `vkms` virtual display if the runner allows it; otherwise
  a headless test of the buffer path and a [SCREEN] check by the user.

**Done when:** the dashboard and the kit gallery run on vkms or a real
display; frame time measured there.
**Out of scope:** GPU (EGL/GBM) output — a later step if 06 shows the need.
