# Glidepane kit, v0 (design)

Status: **approved** (D-030, the user left the choice to Claude). Done:
input components of 02a in `crates/glidepane/kit/input.gp` (Button, IconButton,
Toggle, Checkbox, Radio, Slider) with L2 and L8. Event values are one field,
`event.value`, for every component (the table's `event.on`/`event.index`
became `event.value`).

The kit is a set of about 20 components written in the UI language
(`docs/ui-language-v0.md`), with Rust only where the language cannot reach.
Each component below has a mock-up in `examples/ui/kit.gp`, drawn headless
by `crates/glidepane/tests/kit.rs` into `snapshots/kit_<screen>.png`. All 20
on one sheet: `docs/kit/kit-sheet.png`.

The mock-ups use today's language; their `state` parameter only forces a
look for the pictures. The real components take hover, press and focus from
input, which needs the language changes of §3.

## 1. Principles

- One look across the kit, from theme tokens (crates/glidepane/kit/theme.gp, done in
  phase-2/04): colours `$bg $panel $line $text $dim $accent $on_accent $warn
  $danger $shadow`, radii `$radius $radius_sm $radius_lg`, spacing `$gap
  $pad`, type `$family $text_sm $text_md $text_lg $text_xl`, motion `$fast
  $base $slow`. Three themes: `dark`, `light`, `contrast` (black and white,
  yellow accent, square corners, larger type, no motion). The gallery screen
  examples/ui/gallery.gp shows the kit; snapshots `themes_gallery_*`.
- Targets of at least 40 px for touch (industrial panels), 14 px body text.
- Motion: 120 ms for colour changes, `spring(snappy)` for anything that moves,
  150–250 ms ease-out for things that appear, shorter for things that leave.
- Every state visible without colour alone (border, icon or shape changes too).
- Every component: snapshots per state, a headless input test, and motion
  snapshots at fixed times.

## 2. Components

| # | Component | Picture | Usage (proposed) | Properties | Events | States and motion |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Button | kit_buttons | `Button { label: "Start"; kind: primary; on click: emit start }` | `label`, `kind` (primary, secondary, ghost), `icon`, `disabled` | click | hover, pressed, focus, disabled; fill 120 ms |
| 2 | IconButton | kit_iconbuttons | `IconButton { icon: close; on click: ... }` | `icon`, `tip`, `disabled` | click | as Button; round, 40 px |
| 3 | Toggle | kit_toggles | `Toggle { on: pump; label: "Coolant pump"; on change: pump = event.on }` | `on`, `label`, `disabled` | change | knob `spring(snappy)`, track fill 150 ms |
| 4 | Checkbox | kit_checkboxes | `Checkbox { checked: log; label: "Log alarms" }` | `checked`, `label`, `disabled` | change | check mark draws in 120 ms; focus ring |
| 5 | Radio | kit_radios | `Radio { selected: unit == 0; label: "Metric"; on click: unit = 0 }` | `selected`, `label` | click | dot scales in 120 ms |
| 6 | Slider | kit_sliders | `Slider { value: feed; label: "Feed rate"; on change: feed = event.value }` | `value` 0..1, `min`, `max`, `step`, `label`, `format` | change, commit | drag halo, keyboard arrows, value label |
| 7 | TextField | kit_textfields | `TextField { value: batch; label: "Batch"; placeholder: "Batch number"; error: err }` | `value`, `label`, `placeholder`, `error`, `kind` (text, number) | change, submit | focus border, caret blink, error text fades in |
| 8 | ProgressBar | kit_progress | `ProgressBar { value: done; label: "Batch {done * 100:.0} %" }` | `value`, `label`, `busy` | — | value 300 ms ease-out; busy: sweeping band loop |
| 9 | Gauge | kit_gauges | `Gauge { value: load; caption: "Load"; unit: "%" }` | `value`, `caption`, `unit`, `warn`, `danger` | — | 800 ms ease-in-out; tone by thresholds |
| 10 | Sparkline / Chart | kit_charts | `Sparkline { values: temps; label: "Temperature"; value: "{t:.1} °C" }` | `values`, `label`, `value`, `min`, `max` | — | new point slides in (tween of the list) |
| 11 | List | kit_lists | `List { items: lines; on select: line = event.index }` with a `ListRow` template | `items`, `selected` | select | enter/leave per item, staggered |
| 12 | Tabs | kit_tabsscreen | `Tabs { labels: ["Overview", "Alarms"]; current: tab; on change: tab = event.index }` | `labels`, `current` | change | indicator `spring(snappy)` |
| 13 | Dialog | kit_dialogs | `Dialog { open: ask; title: "Stop the line?"; on confirm: emit stop }` | `open`, `title`, `text`, `confirm`, `cancel` | confirm, cancel | scrim fade 150 ms, card scale 0.96→1 |
| 14 | Toast | kit_toasts | `Toast { message: msg; tone: $warn; shown: msg != "" }` | `message`, `tone`, `shown`, `seconds` | dismiss | enter fade + slide up 250 ms, leave fade 200 ms |
| 15 | Card | kit_cards | `Card { title: "Maintenance due"; body: text { ... } }` | `title`, `body` (children), `actions` | — | hover lift (shadow) 150 ms |
| 16 | Badge | kit_badges | `Badge { text: "3"; tone: $warn }` | `text`, `tone` | — | count change pops (scale spring) |
| 17 | Tooltip | kit_tooltips | `tip: "Emergency stop"` on any control | `tip` | — | fade after 500 ms hover, 100 ms out |
| 18 | Dropdown | kit_dropdowns | `Dropdown { options: recipes; value: recipe; on change: recipe = event.value }` | `options`, `value`, `placeholder` | change | menu fade + slide 120 ms; keyboard up/down |
| 19 | ScrollView | kit_scrollviews | `scroll { ... }` with a thin thumb | `offset` (out), `axis` | — | wheel and drag, momentum (spring), thumb fades |
| 20 | PageStack | kit_pagestacks | `ui.show("Line", Transition::Slide)` plus a back button | screens of the file | back | slide 300 ms, previous page parallax |

## 3. Language changes the kit needs (need your approval)

| # | Change | Needed by | Why it cannot be done today |
| --- | --- | --- | --- |
| L1 | (done, phase-2/02b) Focus and keys: `focusable`, read-only `focused`, handlers `on key`, `on focus`, `on blur`; Tab order = tree order; Enter/Space click the focused element | 1–7, 12, 13, 18 | no keyboard in v0 (§12) |
| L2 | Event values in handlers: `event.x`, `event.y` (element coordinates), `event.key`, `event.text`, `event.index`, `event.value`; new handler `on drag` | 3, 6, 7, 11, 12, 18, 19 | handlers can only `emit` and assign constants/bindings |
| L3 | (done, phase-2/02c, named `field`, `event.value`) `input` element: one line of editable text (caret, selection, copy/paste); `on change` gives `event.text` | 7 | text input is not in v0 |
| L4 | (done, phase-2/03c; `on change` gives the offset) `scroll` element: clips, wheel and drag, momentum; `offset` readable | 11, 18, 19 | no scrolling in v0 |
| L5 | (done, phase-2/03b) `layer: overlay`: drawn above everything, outside parent clips; `on outside` (click elsewhere) | 13, 14, 17, 18 | children are clipped and stacked by tree order |
| L6 | (done, phase-2/03a) `repeat item, i in list` (index with item) and `list[i]` | 11, 12, 18 | mock-ups pass the selected tab twice (name and index) |
| L7 | (done, phase-2/03a) `delay` on `animate`, `enter`, `leave` (stagger from the language: `enter: fade 200ms delay i * 40ms`); built-in `loop(1200ms)`: 0→1 repeating, for busy indicators | 8, 11, 17 | stagger and loops are Rust API only |
| L8 | Components may fire their own events to the user of the component (`event change` in a component, handled as `on change` where it is used) | 3–7, 11–14, 18 | only screens declare events today |

Not proposed: keyframes and sequences in `.gp`. None of the 20 needs them
(D-025 said: decide from real needs); they stay Rust API.
Accessibility (`role`, `label` → accesskit) comes with 02/03, without new syntax
beyond two properties.

Known v0 behaviour kept: `visible: false` keeps its layout space (like CSS
`visibility: hidden`); a child of a false `if` takes none (checked in 02).

## 4. Order of work

02 input components (needs L1, L2, L3, L8), 03 display and structure (L4, L5,
L6, L7), 04 themes, 05 hot reload, 06 scene dump and lints, 07 MCP server,
08 docs, 09 gate. Each language change lands with the first component that
needs it, with parser, checker and runtime tests.
