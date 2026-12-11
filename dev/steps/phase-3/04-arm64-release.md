# 04 — arm64 release builds

**Goal:** Ready-to-copy binaries for the boards chosen in 01.

**Do**
- Release builds for aarch64 (Pi 4/5, i.MX 8M, RK3566/3568) and x86_64 in CI, with
  size-optimised profiles (LTO, strip, panic=abort compared by measurement).
- Measure binary size and start-up (process start to first frame, headless
  and on vkms) per target; results/ file.

**Done when:** CI publishes the binaries as artifacts; sizes and start-up
measured.
**Out of scope:** package repositories (Phase 4).
