# 01i — App images and JPEG

**Goal:** Pixels from the app (camera, decoded video, maps, other libraries)
show inside a screen, and photos load as JPEG (D-058).

**Do**
- `Ui::set_image(name, Pixmap)`: an image the app updates; `image @name` (or
  the chosen spelling) draws it with `fit`; only the region it covers is
  redrawn. Same over MCP for tests (a PNG in an allowed folder).
- JPEG files for `image` with a small, permissively licensed decoder.
- Tests, a measured cost for updating a 640x480 image every frame (x86_64,
  CI), docs.

**Done when:** a test updates an app image for 30 frames and the pictures
follow; a JPEG renders like its PNG within tolerance; the update cost is in
results/.
**Out of scope:** video decoding inside Glidepane (LGPL/GPL, size), hardware
video planes (HMI kit phase).
