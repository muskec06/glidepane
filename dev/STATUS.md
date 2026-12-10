# Status

**Phase:** 2 — Kit and tools (Phase 1 gate passed; user chose to continue, D-029; Phase 1 table in dev/history/phase-1.md)
**Next step:** phase-2/03-components-b (display and structure components; L4 `scroll`, L5 overlay layer, L6 list index, L7 `delay`/`loop`)

| Step | State | Commit |
| --- | --- | --- |
| [01-kit-design](steps/phase-2/01-kit-design.md) | done (approved, D-030) | eae9c88 |
| [02a-input-components](steps/phase-2/02-components-a.md) | done | 5729ca7 |
| [02b-focus-keys](steps/phase-2/02-components-a.md) | done | aa6185d |
| [02c-text-field](steps/phase-2/02-components-a.md) | done | 35c72a5 |
| [03-components-b](steps/phase-2/03-components-b.md) | pending | |
| [04-themes](steps/phase-2/04-themes.md) | pending | |
| [05-hot-reload](steps/phase-2/05-hot-reload.md) | pending | |
| [06-scene-dump-lints](steps/phase-2/06-scene-dump-lints.md) | pending | |
| [07-mcp-server](steps/phase-2/07-mcp-server.md) | pending | |
| [08-docs](steps/phase-2/08-docs.md) | pending | |
| [09-gate](steps/phase-2/09-gate.md) | pending | |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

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

### 02a-input-components — done (5729ca7)
- What exists: examples/ui/kit/input.gp (Icon, Button, IconButton, Toggle, Checkbox, Radio, Slider), examples/ui/controls.gp; language: `emit name(value)`, `event.x/.y/.value`, `on drag`, component `event` relayed to `on name` where used (Env.relay), common property `input`; tests/controls.rs (pointer + 4 snapshots), lang test
- Next step uses: Ui::pointer, `with_event`, Env.relay; kit components as templates for TextField
- Run: `cargo test -p glidepane --test controls`
- Measured: —
- Decision: D-031 (one `event.value`; `input: false` for disabled; unhandled component events dropped; kit in examples/ui/kit/ until packaging in 08)
- Open: no keyboard/focus yet (02b); real-window slider drag not yet checked
