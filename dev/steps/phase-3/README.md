# Phase 3 — Devices (proposed at the Phase 2 gate)

Scope is set with the user (PROJECT.md §9): these steps are a proposal from
what Phase 2 measured. Measured so far, all on x86_64 cloud VMs or CI under
Xvfb: kit screen frame p99 0.4 ms and peak memory 23 MB in a window;
`glidepane` binary 4.9 MB; hot reload p99 under 8 ms. Not measured: any real
board, touch, DRM/KMS output, start-up on a device.

| Step | What | Who |
| --- | --- | --- |
| 01-scope | Pick boards, display stack and the edgeslot/serveslot integration | user |
| 02-drm-kms | Draw straight to a DRM/KMS display (no compositor), CPU renderer | Claude |
| 03-touch | Touch and keys from evdev; gestures the kit needs (tap, drag, scroll) | Claude |
| 04-arm64-release | aarch64 release builds, size and start-up per target | Claude |
| 05-yocto | A meta layer with a recipe for the `glidepane` runtime and an app | Claude |
| 06-device-measure | [DEVICE] first frame, frame time, memory, touch latency on the board | user |
| 07-integration | edgeslot/serveslot integration as scoped in 01 | Claude |
| 08-gate | scripts/gate_phase3.py | both |
