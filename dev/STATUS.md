# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/04-themes

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-focus-keys](steps/phase-2/02-components-a.md) | done | aa6185d |
| [02c-text-field](steps/phase-2/02-components-a.md) | done | 35c72a5 |
| [03a-display](steps/phase-2/03-components-b.md) | done | 0a723e7 |
| [03b-overlays](steps/phase-2/03-components-b.md) | done | 8f77223 |
| [03c-scroll-bench](steps/phase-2/03-components-b.md) | done | 9c40916 |
| [04-themes](steps/phase-2/04-themes.md) | pending | |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | pending | |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 03c-scroll-bench — done (9c40916)
- What exists: element  (ScrollState, Drag, Ui::wheel, Ui::scroll_offset; Layout::set_scroll/replace/content; Target.clips), Transition::Push/Pop, kit PageHeader, examples/ui/scrolling.gp, tests/scrolling.rs; examples/kit_bench.rs + kitbench.gp (render.yml)
- Next step uses: kit files examples/ui/kit/{input,display,overlay}.gp and theme.gp tokens (themes in 04)
- Run: {"frames":600,"kit":{"ui_frame":{"median_ms":0.035,"p99_ms":0.268,"max_ms":0.649},"render_cpu":{"median_ms":0.085,"p99_ms":7.289,"max_ms":8.937},"render_gpu":null,"avg_dirty_share":0.0281},"dashboard":{"ui_frame":{"median_ms":0.056,"p99_ms":0.193,"max_ms":0.335},"render_cpu":{"median_ms":0.410,"p99_ms":1.514,"max_ms":2.701},"render_gpu":null,"avg_dirty_share":0.1771}}
- Measured: kit screen vs dashboard, ui_frame p99 0.27 / 0.18 ms, CPU render p99 4.2 / 0.6 ms (CI x86_64); GPU on CI software Vulkan only (results/2026-12-10-kit-bench-*.json)
- Decision: page stack = Rust Transition::Push/Pop (no new syntax); offset placed in the layout so drawing and input agree
- Open: no overscroll bounce; kit p99 render is the busy band over a larger area; nothing looked at (pixel counts only)

### 03b-overlays — done (8f77223)
- What exists: `layer: overlay` (per-screen overlay group raised last, `Target.overlay` hit first), `on outside` (Zone: element box + its overlays), builtin `root`, `find(list, v)`, `Scene::raise`; kit/overlay.gp (Dialog, Toast, Dropdown), Tooltip + IconButton `tip` in kit/input.gp; examples/ui/overlays.gp; tests/overlays.rs (5 snapshots)
- Next step uses: overlay group per screen; `on outside`; ScrollView should clip normal children but not overlays
- Run: `cargo test -p glidepane --test overlays`
- Measured: —
- Decision: overlays keep their parents' `if` conditions but not their transforms or fades; tooltip/toast timeouts are the app's
- Open: Toast `seconds` (auto-dismiss) not in the language; Dialog has no Escape; nothing looked at (pixel counts only)

### 03a-display — done (0a723e7)
- What exists: language: `repeat item, i in`, `list[i]` (ExprKind::Index), `delay` (Effect::Delay, Timing::Tween.delay), `loop(ms)` (Env.clock), changing-list repeat slots (Value::Item, `#count`), `if` frees layout space (Style.gone), `input: true` hoverable; kit/display.gp (ProgressBar, Gauge, Sparkline, Badge, Card, Tabs, ListRow, List); examples/ui/display.gp; tests/display.rs (8 snapshots)
- Next step uses: `repeat item, i`, `delay`, `input: true`; display.gp as the screen for the 03c bench
- Run: `cargo test -p glidepane --test display`
- Measured: —
- Decision: D-033 (03 split in 03a/b/c; repeat slots by position, min 32, max 1000; false `if` frees layout space)
- Open: Badge pop not done (no "value changed" trigger); Slider min/max/step and TextField kind still open; snapshots checked by pixel counts, not looked at
