# Phase 0 — older handoff notes

### 00-baseline — done (before the repository existed)
- What exists: bench/slint-dash, bench/flutter-dash (same 800x480 dashboard), bench/bench.py (Xvfb: first frame, frame times, RSS, CPU, screenshots)
- Measured: results/2026-12-08-baseline-slint-flutter.json (cloud VM, no GPU)
- Next step uses: the dashboard layout and simulation formulas in bench/slint-dash/src/main.rs (Sim) as the reference screen
- Open: bench needs Flutter SDK + libgtk-3-dev and the Inter fonts copied to bench/flutter-dash/fonts (see pubspec.yaml); `flutter create --platforms=linux .` regenerates the runner; not yet in CI

### 01-landscape — done
- What exists: docs/landscape.md (competitor matrix for points a–e with sources; crate limits), results/2026-12-09-landscape.json
- Result: no competitor meets all five points; nobody documents scene dump, layout lints or matching GPU/CPU output
- Next step uses: renderer candidates femtovg + vello_gpu (GPU), vello_cpu (CPU) for 03; winit has no KMS (own backend later)
- Decision: D-005 (vello compute dropped for devices; tiny-skia dropped)
- Open: vello_cpu arm64 speed unpublished → 03 measures on the arm64 runner; no scripts/check.sh yet (02 adds it)
