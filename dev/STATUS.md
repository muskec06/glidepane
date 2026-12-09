# Status

**Phase:** 1 — Engine (Phase 0 gate passed; user chose to continue, D-017)
**Next step:** phase-1/08-gate (phase gate: user decides; user watches the videos [SCREEN])

| Step | State | Commit |
| --- | --- | --- |
| [01-language-design](steps/phase-1/01-language-design.md) | done (approved) | ade5943 |
| [02-parser](steps/phase-1/02-parser.md) | done | d7d3943 |
| [03-layout-text](steps/phase-1/03-layout-text.md) | done | ccb0b2b |
| [04a-bindings-events](steps/phase-1/04-bindings-events.md) | done | 63b0cf7 |
| [04b-window-input](steps/phase-1/04-bindings-events.md) | done | 1b5f29b |
| [05-dashboard-gp](steps/phase-1/05-dashboard-gp.md) | done | 9c61643 |
| [06a-language-animation](steps/phase-1/06-animation-effects.md) | done | 4508b27 |
| [06b-motion-effects](steps/phase-1/06-animation-effects.md) | done | 356eb21 |
| [06c-page-transition](steps/phase-1/06-animation-effects.md) | done | ae9e0f9 |
| [07a-animations-glidepane](steps/phase-1/07-reference-animations.md) | done | cf355f9 |
| [07b-animations-slint](steps/phase-1/07-reference-animations.md) | done | 40546d2 |
| [07c-animations-flutter-videos](steps/phase-1/07-reference-animations.md) | done | 96f045d |
| [08-gate](steps/phase-1/08-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 07c-animations-flutter-videos — done (96f045d)
- What exists: bench/animations/flutter/ (lib/main.dart, build.sh; real springs), run.py `--videos DIR` (ffmpeg x11grab, hstack glidepane|slint|flutter, `rest_frame_diff_vs_glidepane`), bench.yml job `animations` builds all three, uploads animations-ci.json + videos/
- Next step uses: results/2026-12-09-animations-ci.json (`summary.<toolkit>.<animation>`), artifact `animations` videos for the [SCREEN] check
- Run: `xvfb-run -a python3 bench/animations/run.py --runs 3 --videos /tmp/v`
- Measured: CI x86_64 Xvfb, 3 x 9 s per animation, 90 runs (results/2026-12-09-animations-ci.json): dropped frames Glidepane 0 / Slint 0 / Flutter 11; CPU 0.4–1.2 % / 2.3–6.5 % / 16–65 %; peak RSS 19–21 / 122–129 / 232–246 MB; rest frames equal within 0.32 %
- Decision: fixed in 07b's Slint app: screens were centred at (400,240) (component without size), so 07b's Slint numbers were wrong and the file was removed; Slint now exits on a timer (a still screen draws no frames)
- Open: "render" differs in meaning per toolkit; video start offsets differ by start-up time

### 07b-animations-slint — done (40546d2)
- What exists: bench/animations/slint/ (ui/anims.slint, `slint-anims --screen NAME`, ANIM_SECONDS → raw frames); run.py now runs toolkits glidepane/slint/flutter with one rule (frames in [k·1500, k·1500+window], interval > 25 ms = drop), raw `runs` + `summary`; Glidepane frames carry an idle flag; bench.yml job `animations`
- Next step uses: same CLI contract for Flutter (`--screen NAME`, `step` +1 every 1500 ms, ANIM_SECONDS → `{"mode":"anim","frames":[[t,render],...]}`), binary path in run.py TOOLKITS["flutter"]
- Run: `xvfb-run -a python3 bench/animations/run.py --toolkits glidepane,slint`
- Measured: superseded — Slint screens were drawn offset (fixed in 07c); see 07c
- Decision: D-027 (Slint on femtovg; springs approximated by ease-out-back / ease-out-elastic)
- Open: "render" is not the same quantity across toolkits (documented in README)

### 07a-animations-glidepane — done (cf355f9)
- What exists: bench/animations/README.md (spec of 10 animations, `in step: int` +1 every 1500 ms), glidepane.gp (10 screens), run.py (Xvfb runs, wait4 CPU/RSS, frame dumps); dashboard example `--gp F --screen NAME`, `--png --at MS`, `ANIM_SECONDS` (gp.rs `Recorder`); tests/animations.rs + snapshots/refanim_*
- Next step uses: same spec/README for Slint and Flutter apps; run.py output shape (`animations.<name>.{render_median_ms, interval_p99_ms, dropped, cpu_percent, peak_rss_mb}`); frames out/anim/<name>_tNNNN.png
- Run: `xvfb-run -a python3 bench/animations/run.py --runs 3 --frames /tmp/anim`
- Measured: CI Xvfb, 3 runs x 9 s, x86_64 and aarch64 (results/2026-12-09-animations-glidepane.json): 0 dropped frames in all 10; render median 0.05–1.23 ms; interval p99 ≤ 17.8 ms; CPU 0.5–2.1 %; peak RSS 17–21.5 MB
- Decision: D-026 (07 split; cascade uses 8 literal durations because v0 durations must be literal)
- Open: phase-0 code count now 1.83x Slint (limit 2x)
