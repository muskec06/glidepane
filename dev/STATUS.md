# Status

**Phase:** 3 — Devices (Phase 2 gate passed; user chose to continue, D-041; Phase 2 table in dev/history/phase-1.md)
**Next step:** phase-3/06-device-measure [DEVICE]: waiting for the user to run `scripts/device_bench.py` on Raspberry Pi 4/5 and an x86_64 PC (user chose these first), then T3 Gemstone O1 (TI AM67A, aarch64) and BeagleBone Black (armv7, release archive); i.MX 8M and RK356x later

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | done | df84f74 |
| [03-touch](steps/phase-3/03-touch.md) | done | 6f5545c |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | done | e250046 |
| [05-yocto](steps/phase-3/05-yocto.md) | done | e22975b |
| [06-device-measure](steps/phase-3/06-device-measure.md) | partial: script ready, board runs pending [DEVICE] | b2fb948 |
| [07-gate](steps/phase-3/07-gate.md) | pending | — |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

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

### 03-touch — done (6f5545c; test fixes fa71842, 59e3721)
- What exists: input.rs (Decoder: MT protocol B / single touch / keys -> Action; key_name; Mapping panel->screen; Linux Devices::open/poll, EVIOCGRAB); kms.rs applies input each frame and while idle, prints {"event":..}, final line has "values"; `run --input --no-input --touch-rotate`; scripts/touch_test.py (uinput) in kms.yml
- Next step uses: `glidepane run` as the device binary; kms.yml for arm64 builds
- Run: `sudo python3 scripts/touch_test.py` (needs /dev/uinput, /dev/dri)
- Measured: vkms (driver checked) x86_64/arm64: interval p99 16.70/16.75 ms, render p99 0.12/0.13 ms, copy p99 0.15/0.32 ms, first frame 21.5/22.3 ms after load (results/2026-12-12-kms-vkms-ci.json)
- Decision: D-044 (evdev read directly, no libinput; first finger = pointer; devices grabbed; tests pick vkms by device name)
- Open: no mouse/wheel on KMS; no hot-plug of input devices; no multi-finger gestures; input latency not measured
