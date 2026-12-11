# 03 — Install paths

**Goal:** Each install path in the README works on a clean system.

**Do**
- Channels (D-050): the archive, `cargo install glidepane` (crates.io; all
  workspace crates pass `cargo publish --dry-run`, names checked free on
  2026-12-11), and .deb packages for amd64, arm64 and armhf.
- Test in CI containers: the archive and the .deb on Debian 11/12 and Ubuntu
  22.04/24.04 (x86_64, arm64; armv7 under qemu), `cargo install` from a
  local registry copy (`cargo package`). Publishing to crates.io needs the
  user's token and happens at launch (07).
- Fonts: shipped beside the binary or from `fonts-inter`; a clear error otherwise.

**Done when:** every README install command ran in CI on a clean image.
**Out of scope:** Windows and macOS (not targets).
