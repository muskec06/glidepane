# Status

**Phase:** 0 — Proof
**Next step:** phase-0/01-landscape

| Step | State | Commit |
| --- | --- | --- |
| [01-landscape](steps/phase-0/01-landscape.md) | pending | |
| [02-skeleton](steps/phase-0/02-skeleton.md) | pending | |
| [03-render-spike](steps/phase-0/03-render-spike.md) | pending | |
| [04-scene](steps/phase-0/04-scene.md) | pending | |
| [05-dashboard](steps/phase-0/05-dashboard.md) | pending | |
| [06-gate](steps/phase-0/06-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 00-baseline — done (before the repository existed)
- What exists: bench/slint-dash, bench/flutter-dash (same 800x480 dashboard), bench/bench.py (Xvfb: first frame, frame times, RSS, CPU, screenshots)
- Measured: results/2026-12-08-baseline-slint-flutter.json (cloud VM, no GPU)
- Next step uses: the dashboard layout and simulation formulas in bench/slint-dash/src/main.rs (Sim) as the reference screen
- Open: bench needs Flutter SDK + libgtk-3-dev and the Inter fonts copied to bench/flutter-dash/fonts (see pubspec.yaml); `flutter create --platforms=linux .` regenerates the runner; not yet in CI
