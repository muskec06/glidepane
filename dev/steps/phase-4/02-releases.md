# 02 — Tagged releases

**Goal:** A version tag produces a downloadable, checkable release.

**Do**
- release.yml on a `v*` tag: the x86_64, aarch64 and armv7 archives,
  SHA256SUMS, release notes from a CHANGELOG entry; published as a GitHub
  Release (publishing needs the user's go-ahead from 01).
- `glidepane --version` prints the tag; the archive names carry it.

**Done when:** a test tag on a fork or a pre-release shows every asset and
the sums verify after download.
**Out of scope:** package repositories other than those chosen in 01.
