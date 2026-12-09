#!/usr/bin/env bash
# Installs what check.sh needs. Optional: --bench also installs what bench/ needs
# (Xvfb, ffmpeg, Mesa GL/EGL/Vulkan, GTK, Inter fonts; Flutter itself: see .github/workflows/bench.yml).
set -euo pipefail
rustup component add rustfmt clippy
if [ "${1:-}" = "--bench" ]; then
  sudo apt-get update -q
  sudo apt-get install -y -q xvfb ffmpeg mesa-utils libgl1-mesa-dri fonts-inter libgtk-3-dev \
    clang cmake ninja-build pkg-config libfontconfig-dev libxkbcommon-x11-0 \
    libegl1 libegl-mesa0 mesa-vulkan-drivers
fi
