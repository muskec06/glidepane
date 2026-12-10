# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/03b-overlays (L5 overlay layer + `on outside`; Dialog, Toast, Tooltip, Dropdown)

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-focus-keys](steps/phase-2/02-components-a.md) | done | aa6185d |
| [02c-text-field](steps/phase-2/02-components-a.md) | done | 35c72a5 |
| [03a-display](steps/phase-2/03-components-b.md) | done | 0a723e7 |
| [03b-overlays](steps/phase-2/03-components-b.md) | pending | |
| [03c-scroll-bench](steps/phase-2/03-components-b.md) | pending | |
| [04-themes](steps/phase-2/04-themes.md) | pending | |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | pending | |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 03a-display — done (0a723e7)
- What exists: language: `repeat item, i in`, `list[i]` (ExprKind::Index), `delay` (Effect::Delay, Timing::Tween.delay), `loop(ms)` (Env.clock), changing-list repeat slots (Value::Item, `#count`), `if` frees layout space (Style.gone), `input: true` hoverable; kit/display.gp (ProgressBar, Gauge, Sparkline, Badge, Card, Tabs, ListRow, List); examples/ui/display.gp; tests/display.rs (8 snapshots)
- Next step uses: `repeat item, i`, `delay`, `input: true`; display.gp as the screen for the 03c bench
- Run: `cargo test -p glidepane --test display`
- Measured: —
- Decision: D-033 (03 split in 03a/b/c; repeat slots by position, min 32, max 1000; false `if` frees layout space)
- Open: Badge pop not done (no "value changed" trigger); Slider min/max/step and TextField kind still open; snapshots checked by pixel counts, not looked at

### 02c-text-field — done (35c72a5)
- What exists: element `field` (ui/field.rs `Edit::key`, `caret_at`; mod.rs `paint_field`, `edit`, `place_caret`, `Ui::clipboard`/`set_clipboard`), kit TextField, controls.gp screen Fields, scripts/window_input_test.py (render.yml), dashboard `GP_WATCH`
- Next step uses: `field`, `run_with(target, event, value)`; window_input_test.py as the pattern for real-window checks
- Run: `xvfb-run -a python3 scripts/window_input_test.py` (after `cargo build --release -p glidepane --example dashboard`)
- Measured: window input test 8/8 passed (this container, Xvfb); latency not measured
- Decision: field is controlled (shows its bound text; `on change` stores it); `event.value` also for fields (D-031); internal clipboard
- Open: no caret blink, no `kind: number`, no system clipboard or IME; error text fades in only from the next frame

### 02b-focus-keys — done (aa6185d)
- What exists: language: common `focusable`, builtin `focused`, handlers `on key` (`event.key`), `on focus`, `on blur`; ui/mod.rs `Ui::key` (Tab order, Enter/Space click), `set_focus`, `can_focus`; handlers run `prop_pass` first; kit focus rings + slider keys; dashboard window.rs maps winit keys
- Next step uses: `Ui::key(name)`, `focused`, `on key` for the caret/editing of `field`
- Run: `cargo test -p glidepane --test controls`
- Measured: —
- Decision: D-032 (text element named `field`; ring shows on click focus too; key names)
- Open: slider track/knob were not drawn in 02a (children used own `w`); fixed, a lint for own-size self reference goes to 06; real-window keys not yet checked (02c xdotool)
