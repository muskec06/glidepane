# 02 — Tagged releases

**Goal:** A version tag produces a downloadable, checkable release.

**Do**
- release.yml on a `v*` tag: the x86_64, aarch64 and armv7 archives and
  .deb packages (from 03), SHA256SUMS, release notes from a CHANGELOG entry;
  published as a GitHub Release. First version: 0.1.0 (D-050). The first
  real tag is pushed at launch (07), with the user's go-ahead.
- `glidepane --version` prints the tag; the archive names carry it.

**Done when:** a test tag on a fork or a pre-release shows every asset and
the sums verify after download.
**Out of scope:** package repositories other than those chosen in 01.
