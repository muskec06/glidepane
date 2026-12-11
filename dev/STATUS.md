# Status

**Phase:** 3 — Devices (Phase 2 gate passed; user chose to continue, D-041; Phase 2 table in dev/history/phase-1.md)
**Next step:** phase-3/04-arm64-release

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | done | df84f74 |
| [03-touch](steps/phase-3/03-touch.md) | done | 6f5545c |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | pending | — |
| [05-yocto](steps/phase-3/05-yocto.md) | pending | — |
| [06-device-measure](steps/phase-3/06-device-measure.md) | pending [DEVICE] | — |
| [07-gate](steps/phase-3/07-gate.md) | pending | — |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 03-touch — done (6f5545c; test fixes fa71842, 59e3721)
- What exists: input.rs (Decoder: MT protocol B / single touch / keys -> Action; key_name; Mapping panel->screen; Linux Devices::open/poll, EVIOCGRAB); kms.rs applies input each frame and while idle, prints {"event":..}, final line has "values"; `run --input --no-input --touch-rotate`; scripts/touch_test.py (uinput) in kms.yml
- Next step uses: `glidepane run` as the device binary; kms.yml for arm64 builds
- Run: `sudo python3 scripts/touch_test.py` (needs /dev/uinput, /dev/dri)
- Measured: vkms (driver checked) x86_64/arm64: interval p99 16.70/16.75 ms, render p99 0.12/0.13 ms, copy p99 0.15/0.32 ms, first frame 21.5/22.3 ms after load (results/2026-12-12-kms-vkms-ci.json)
- Decision: D-044 (evdev read directly, no libinput; first finger = pointer; devices grabbed; tests pick vkms by device name)
- Open: no mouse/wheel on KMS; no hot-plug of input devices; no multi-finger gestures; input latency not measured

### 02-drm-kms — done (df84f74)
- What exists: kms.rs (Rotation, place, blit, grab; Linux: run(&mut Ui, &Options) -> JSON line; dumb buffers, vblank flips, damage per buffer, CRTC restore, SIGINT/SIGTERM); `glidepane run FILE [--device --mode --rotate --frames --seconds --grab]`; scripts/kms_test.py; .github/workflows/kms.yml (vkms, x86_64 + arm64)
- Next step uses: the present loop in kms.rs (input goes where `ui.frame` is called); Ui::pointer/key
- Run: `sudo python3 scripts/kms_test.py` (needs /dev/dri; CI loads vkms)
- Measured: superseded — that run may have used the runner's own card, not vkms; see 03
- Decision: D-043 (drm crate; CPU dumb buffers, no GPU path; screen keeps its .gp size, centred, software rotation)
- Open: no scaling to the mode; not on a real board yet; GPU (GBM/EGL) only if 06 needs it

### 01-scope — done
- What exists: D-042 (boards Pi 4/5, i.MX 8M, RK3566/3568, x86_64 PC; DRM/KMS first; Yocto layer only); dev/steps/phase-3/ updated (integration step dropped, gate is 07)
- Next step uses: crates/glidepane/examples/dashboard/window.rs present path; Ui::frame damage rects
- Run: —
- Measured: —
- Decision: D-041 (continue; kit name open until Phase 4), D-042 (scope)
