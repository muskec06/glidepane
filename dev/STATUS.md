# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/06-scene-dump-lints

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-focus-keys](steps/phase-2/02-components-a.md) | done | aa6185d |
| [02c-text-field](steps/phase-2/02-components-a.md) | done | 35c72a5 |
| [03a-display](steps/phase-2/03-components-b.md) | done | 0a723e7 |
| [03b-overlays](steps/phase-2/03-components-b.md) | done | 8f77223 |
| [03c-scroll-bench](steps/phase-2/03-components-b.md) | done | 9c40916 |
| [04-themes](steps/phase-2/04-themes.md) | done | baa9002 |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | done | e057d1b |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 05-hot-reload — done (e057d1b)
- What exists: ui/reload.rs (Watch: mtime+size of Program.paths; Ui::files_changed, Ui::reload(now) -> Reloaded {ms, kept, files}); keeps in/out of same type, built screens, current screen, theme, callbacks; errors keep the old UI; gp_dashboard polls every 250 ms and prints {"reload":..}; fix: callbacks ran again for untaken events (Ui.dispatched); tests/reload.rs, scripts/window_reload_test.py (render.yml), examples/reload_bench.rs
- Next step uses: Program.paths, Loader errors (errors_json) for lint output; Ui::counts for the scene dump
- Run: `cargo run --release -p glidepane --example reload_bench -- 200`
- Measured: reload median/p99 dashboard 2.2/3.7 ms, gallery 3.9/7.7 ms; with full CPU render 4.2/6.9 and 7.7/13.5 ms (Xeon 2.1 GHz, results/2026-12-10-reload-x86_64.json); window test 7/7 under Xvfb
- Decision: D-035 (std polling, no watcher crate; whole-UI rebuild)
- Open: prop values, focus and scroll offsets reset on reload; a changed screen size changes the scene size (window not resized)

### 04-themes — done (baa9002)
- What exists: tokens are signals (value::Tokens); Ui::set_theme(name, ms), Ui::themes, Ui::theme (ThemeAnim: colours linear, others at once; screen fill follows); `animate x: $token` allowed; 0 ms tween = no motion; theme.gp: dark, light, contrast (23 tokens); kit uses colour/radius/gap/pad/type/motion tokens; examples/ui/gallery.gp; tests/themes.rs (3 snapshots, switch tests); GP_THEME and `emit next_theme` in the gp_dashboard example
- Next step uses: Ui::load + set_theme (keep the theme across a reload); Loader file list for watching
- Run: `cargo test -p glidepane --test themes`
- Measured: — (switch cost not measured)
- Decision: D-034 (theme switch is host API, no language statement; animated props snap while tokens change)
- Open: theme chosen from .gp not possible; Gauge/List motion and focus-ring radii stay literal; snapshots checked by pixel counts only

### 03c-scroll-bench — done (9c40916)
- What exists: element `scroll` (ScrollState, Drag, Ui::wheel, Ui::scroll_offset; Layout::set_scroll/replace/content; Target.clips), Transition::Push/Pop, kit PageHeader, examples/ui/scrolling.gp, tests/scrolling.rs; examples/kit_bench.rs + kitbench.gp (render.yml)
- Next step uses: kit files examples/ui/kit/{input,display,overlay}.gp and theme.gp tokens (themes in 04)
- Run: `cargo run --release -p glidepane --example kit_bench -- --bench 600`
- Measured: kit screen vs dashboard, ui_frame p99 0.27 / 0.18 ms, CPU render p99 4.2 / 0.6 ms (CI x86_64); GPU on CI software Vulkan only (results/2026-12-10-kit-bench-*.json)
- Decision: page stack = Rust Transition::Push/Pop (no new syntax); offset placed in the layout so drawing and input agree
- Open: no overscroll bounce; kit p99 render is the busy band over a larger area; nothing looked at (pixel counts only)
