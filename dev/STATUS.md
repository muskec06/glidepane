# Status

**Phase:** 3 — Devices (Phase 2 gate passed; user chose to continue, D-041; Phase 2 table in dev/history/phase-1.md)
**Next step:** user decision at the Phase 3 gate (continue to Phase 4 / change / stop); Phase 4 draft in dev/steps/phase-4/

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | done | df84f74 |
| [03-touch](steps/phase-3/03-touch.md) | done | 6f5545c |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | done | e250046 |
| [05-yocto](steps/phase-3/05-yocto.md) | done | e22975b |
| [06-device-measure](steps/phase-3/06-device-measure.md) | deferred by the user to phase-4/06 (D-048); script ready | b2fb948 |
| [07-gate](steps/phase-3/07-gate.md) | done, gate passed; waiting for the user's decision | dc77f96 |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 07-gate — done, gate passed (dc77f96; CI fix 8d355ae)
- What exists: scripts/gate_phase3.py (run in kms.yml on vkms + uinput); dev/steps/phase-4/ (draft, 8 steps); scripts/device_bench.py; armv7 release job (17e7e7f)
- Next step uses: the user's decision; then phase-4/01-scope
- Run: `python3 scripts/gate_phase3.py --out gate.json` (needs sudo, /dev/dri, /dev/uinput)
- Measured: CI run 48805550550 x86_64/arm64: all 5 gate rows met; binary 5.0/3.9 MB; first KMS frame from process start 16.0/15.8 ms; kit interval p99 16.70/17.30 ms; dashboard render median 0.19/0.24 ms (results/2026-12-11-gate-phase3-ci.json). Boards: not measured
- Decision: D-047 (armv7 archive), D-048 (board numbers deferred to phase-4/06)
- Open: real boards, full Yocto image build, touch latency

### 05-yocto — done (e22975b; CI fixes 9cb0262, 56278d6)
- What exists: yocto/meta-glidepane (glidepane_git.bb cargo class, skipped below Rust 1.85; glidepane-bin from GLIDEPANE_ARCHIVE, RPROVIDES glidepane; fonts-inter_4.1.bb; glidepane-demo: app.gp + glidepane-app.service); scripts/yocto_crates.py (writes glidepane-crates.inc, --check, --srcrev); .github/workflows/yocto.yml
- Next step uses: `IMAGE_INSTALL:append = " glidepane-demo"` on the user's board image; the release tarball for glidepane-bin
- Run: `python3 scripts/yocto_crates.py --check`
- Measured: CI run 48789680826: scarthgap parse ok (glidepane skipped, demo graph resolves via glidepane-bin); whinlatter parse + `-c fetch` of git, 394 crates and Inter ok, demo graph 1181 tasks resolves. Image build: not measured
- Decision: D-046
- Open: no full bitbake build (too big for a hosted runner) -> step 06 on the user's build machine; SRCREV must be bumped by hand (yocto_crates.py --srcrev)

### 04-arm64-release — done (e250046)
- What exists: .github/workflows/release.yml (build in rust:1-bullseye, package glidepane-linux-<arch>.tar.gz with fonts/ + licences + 2 examples, run on debian:11-slim, measure); scripts/startup.py; scripts/release_profiles.py; profiles release-s/-z; Fonts::inter() looks in `fonts/` beside the exe
- Next step uses: the bullseye build command and the tarball layout for the Yocto recipe
- Run: `python3 scripts/startup.py --bin target/release/glidepane [--device /dev/dri/cardN]`
- Measured: CI x86_64/aarch64: binary 5.0/3.9 MB (archive 3.3/3.0 MB); exec 0.6/1.0 ms; render gallery 18.3/22.7 ms; process start to first KMS frame 15.9/15.9 ms (results/2026-12-12-release-ci.json); profiles (x86_64 VM): opt 3/s/z = 5.0/3.9/3.7 MB, gallery render 22/42/46 ms (results/2026-12-12-release-profiles-x86_64.json); musl static: kit render p99 +28 % (not kept)
- Decision: D-045 (opt-level 3; glibc 2.31 dynamic build, not musl; fonts shipped beside the binary)
- Open: no signed/published releases (Phase 4); armv7 not built
