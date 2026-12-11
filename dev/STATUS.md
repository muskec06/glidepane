# Status

**Phase:** 3 — Devices (Phase 2 gate passed; user chose to continue, D-041; Phase 2 table in dev/history/phase-1.md)
**Next step:** phase-3/03-touch

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-3/01-scope.md) | done (D-042) | — |
| [02-drm-kms](steps/phase-3/02-drm-kms.md) | done | df84f74 |
| [03-touch](steps/phase-3/03-touch.md) | pending | — |
| [04-arm64-release](steps/phase-3/04-arm64-release.md) | pending | — |
| [05-yocto](steps/phase-3/05-yocto.md) | pending | — |
| [06-device-measure](steps/phase-3/06-device-measure.md) | pending [DEVICE] | — |
| [07-gate](steps/phase-3/07-gate.md) | pending | — |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 02-drm-kms — done (df84f74)
- What exists: kms.rs (Rotation, place, blit, grab; Linux: run(&mut Ui, &Options) -> JSON line; dumb buffers, vblank flips, damage per buffer, CRTC restore, SIGINT/SIGTERM); `glidepane run FILE [--device --mode --rotate --frames --seconds --grab]`; scripts/kms_test.py; .github/workflows/kms.yml (vkms, x86_64 + arm64)
- Next step uses: the present loop in kms.rs (input goes where `ui.frame` is called); Ui::pointer/key
- Run: `sudo python3 scripts/kms_test.py` (needs /dev/dri; CI loads vkms)
- Measured: vkms 1024x768@60, CI x86_64/arm64: interval p99 16.9/17.1 ms, render p99 0.14/0.11 ms, copy p99 0.15/0.24 ms; first frame 3.0/2.5 ms after load (results/2026-12-12-kms-vkms-ci.json)
- Decision: D-043 (drm crate; CPU dumb buffers, no GPU path; screen keeps its .gp size, centred, software rotation)
- Open: no scaling to the mode; not on a real board yet; GPU (GBM/EGL) only if 06 needs it

### 01-scope — done
- What exists: D-042 (boards Pi 4/5, i.MX 8M, RK3566/3568, x86_64 PC; DRM/KMS first; Yocto layer only); dev/steps/phase-3/ updated (integration step dropped, gate is 07)
- Next step uses: crates/glidepane/examples/dashboard/window.rs present path; Ui::frame damage rects
- Run: —
- Measured: —
- Decision: D-041 (continue; kit name open until Phase 4), D-042 (scope)

### 09-gate — gate passed, decision pending (74322ec)
- What exists: scripts/gate_phase2.py (KIT map: component -> example, snapshots, test; lint sweep; scripted MCP session; window bench with peak RSS; reload bench), render.yml step; results/2026-12-11-gate-phase2-{x86_64,ci}.json; dev/steps/phase-3/ (proposal); report dev/reports/2026-12-11-phase-2-final.md
- Next step uses: the user's answers (go/stop, kit name, Phase 3 scope) -> DECISIONS, then phase-3/01
- Run: `xvfb-run -a python3 scripts/gate_phase2.py --no-tests`
- Measured: CI x86_64/arm64: kit window frame p99 0.18/0.14 ms, peak RSS 23.3/21.6 MB; reload p99 4.2/3.4 ms; MCP session 17/13 ms
- Decision: D-040 (gate counts display-only components by a state/motion test; kit docs show real-component snapshots)
- Open: no board, touch or DRM/KMS numbers (Phase 3)
