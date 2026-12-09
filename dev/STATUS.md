# Status

**Phase:** 0 — Proof
**Next step:** phase-0/03-render-spike

| Step | State | Commit |
| --- | --- | --- |
| [01-landscape](steps/phase-0/01-landscape.md) | done | b0db2c3 |
| [02-skeleton](steps/phase-0/02-skeleton.md) | done | 0de9651 |
| [03-render-spike](steps/phase-0/03-render-spike.md) | pending | |
| [04-scene](steps/phase-0/04-scene.md) | pending | |
| [05-dashboard](steps/phase-0/05-dashboard.md) | pending | |
| [06-gate](steps/phase-0/06-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 02-skeleton — done (0de9651)
- What exists: crates/glidepane-core (Scene, Node, Color, Rect, Property<T>), crates/glidepane-render (Renderer trait, Pixmap PNG encode/decode, ReferenceRenderer, snapshot::{assert_snapshot, compare, Tolerance}), crates/glidepane (facade, examples/hello)
- Scripts: scripts/check.sh (fmt, clippy, test, licences.py, py syntax), setup.sh [--bench], progress.py; CI: ci.yml (x86_64 + arm64), bench.yml (Slint/Flutter under Xvfb, artifact "baseline")
- Next step uses: `impl Renderer` per candidate; `assert_snapshot(name, &pixmap, Tolerance::CROSS_RENDERER)`; snapshots/ at root, GLIDEPANE_UPDATE_SNAPSHOTS=1 writes
- Measured (CI ubuntu-24.04, Xeon 6975P-C, llvmpipe): Slint femtovg 1.84 ms median frame, 97 ms first frame, 135 MB; Flutter 13.6 ms, 190 ms, 277 MB (results/2026-12-09-baseline-ci.json)
- Decision: D-006 (CI runner is the reference machine), D-007 (licence allowlist)

### 01-landscape — done
- What exists: docs/landscape.md (competitor matrix for points a–e with sources; crate limits), results/2026-12-09-landscape.json
- Result: no competitor meets all five points; nobody documents scene dump, layout lints or matching GPU/CPU output
- Next step uses: renderer candidates femtovg + vello_gpu (GPU), vello_cpu (CPU) for 03; winit has no KMS (own backend later)
- Decision: D-005 (vello compute dropped for devices; tiny-skia dropped)
- Open: vello_cpu arm64 speed unpublished → 03 measures on the arm64 runner; no scripts/check.sh yet (02 adds it)

### 00-baseline — done (before the repository existed)
- What exists: bench/slint-dash, bench/flutter-dash (same 800x480 dashboard), bench/bench.py (Xvfb: first frame, frame times, RSS, CPU, screenshots)
- Measured: results/2026-12-08-baseline-slint-flutter.json (cloud VM, no GPU)
- Next step uses: the dashboard layout and simulation formulas in bench/slint-dash/src/main.rs (Sim) as the reference screen
- Open: bench needs Flutter SDK + libgtk-3-dev and the Inter fonts copied to bench/flutter-dash/fonts (see pubspec.yaml); `flutter create --platforms=linux .` regenerates the runner; not yet in CI
