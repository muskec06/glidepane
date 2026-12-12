# The kit

`use "@kit"` loads the kit built into the binary: a theme with 24 tokens
(three themes: dark, light, contrast) and the components below. Parts can be
loaded alone: `use "@kit/theme.gp"`, `"@kit/input.gp"`, `"@kit/display.gp"`,
`"@kit/overlay.gp"`. The sources are in `crates/glidepane/kit/`.

Every component is focusable where it takes input (Tab and click; Enter and
Space click it) and has snapshot and input tests; the pictures below are
those snapshots (states such as hover, focus, typing and open menus are
reached by input in the tests). The design mock-ups of the kit are in
[kit-v0.md](../kit-v0.md). Events are handled where the component is used:
`Toggle { on: pump; on change: pump = event.value }`.

## Input

<!-- file: examples/guide/kit-input.gp -->
```gp
// Input components of the kit (docs/guide/kit.md).
use "@kit"

screen KitInput {
  size: 440, 330; fill: $bg
  out pump: bool = true
  out log: bool = false
  out unit: int = 0
  out feed: float = 0.6
  out name: string = "Ada"
  event start

  Button { at: 20, 20; label: "Start"; kind: "primary"; on click: emit start }
  Button { at: 144, 20; label: "Pause" }
  Button { at: 268, 20; label: "Skip"; kind: "ghost" }
  IconButton { at: 380, 20; d: svg("M6 6 L18 18 M18 6 L6 18"); tip: "Close" }
  Toggle { at: 20, 80; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Checkbox { at: 20, 120; checked: log; label: "Log alarms"; on change: log = event.value }
  Radio { at: 220, 80; selected: unit == 0; label: "Metric"; on select: unit = 0 }
  Radio { at: 220, 120; selected: unit == 1; label: "Imperial"; on select: unit = 1 }
  Slider { at: 20, 160; value: feed; label: "Feed rate"; on change: feed = event.value }
  TextField { at: 20, 220; value: name; label: "Operator"; placeholder: "Name"; on change: name = event.value }
}
```

![kit-input.gp](../../snapshots/guide_kit_input.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `Button` | `label`, `kind` ("secondary"; "primary", "ghost"), `disabled` (false) | `click` | [buttons](../../snapshots/controls_rest.png) |
| `IconButton` | `d` (an `svg("...")` path on a 24 px grid), `disabled`, `tip` ("") | `click` | [icon buttons](../../snapshots/controls_rest.png) |
| `Toggle` | `on`, `label` (""), `disabled` | `change` (the new state) | [toggles](../../snapshots/controls_toggle_t060.png) |
| `Checkbox` | `checked`, `label`, `disabled` | `change` (the new state) | [checkboxes](../../snapshots/controls_hover_toggled.png) |
| `Radio` | `selected`, `label`, `disabled` | `select` | [radios](../../snapshots/controls_rest.png) |
| `Slider` | `value` (0..1), `label`, `disabled` | `change` (the value; drag, arrows 5 %, Home, End) | [sliders](../../snapshots/controls_slider_pressed.png) |
| `TextField` | `value`, `label` (""), `placeholder` (""), `error` (""), `disabled` | `change` (the text, on every edit; store it), `submit` (Enter) | [text fields](../../snapshots/fields_typed_error.png) |
| `Tooltip` | `text`, `shown` (put it inside the control; `tip` on IconButton) | — | [tooltips](../../snapshots/overlays_tooltip.png) |
| `Icon` | `d`, `tone` ($text), `size` (24) | — | — |

## Data

A trend and a table fed by the app: set `temp` or `batches` with `Ui::set`
(or the MCP `set` tool, nested JSON arrays for `batches`) and they follow.

<!-- file: examples/guide/kit-data.gp -->
```gp
// Data components of the kit (docs/guide/kit.md): a trend and a table, fed
// by the app through `in` values.
use "@kit"

screen KitData {
  size: 800, 480; fill: $bg
  in temp: list<float> = [61, 62, 64, 63, 66, 68, 67, 70, 72, 71, 74, 73]
  in limit: list<float> = [65, 65, 66, 66, 67, 68, 68, 69, 70, 70, 71, 72]
  in batches: list<list<string>> = [
    ["B-1021", "Mix", "284", "OK"], ["B-1022", "Fill", "280", "OK"], ["B-1023", "Seal", "12", "Stopped"],
    ["B-1024", "Mix", "301", "OK"], ["B-1025", "Fill", "296", "OK"], ["B-1026", "Seal", "290", "OK"]
  ]
  out row: int = 2

  TrendChart {
    at: 20, 20; size: 760, 210; title: "Oven temperature"; unit: "°C"; min: 55; max: 80
    series: [temp, limit]; names: ["Zone 1", "Set point"]; x_labels: ["08:00", "09:00", "10:00", "11:00"]; limits: [76]
  }
  Table {
    at: 20, 250; size: 760, 210; columns: ["Batch", "Step", "Parts", "State"]
    widths: [200, 200, 160, 176]; aligns: ["start", "start", "end", "start"]
    rows: batches; selected: row; on select: row = event.value
  }
}
```

![kit-data.gp](../../snapshots/guide_kit_data.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `TrendChart` | `series` (up to 4 lists of values), `names` ([]), `title` (""), `unit` (""), `min` (0), `max` (1), `decimals` (0) for the five y labels, `x_labels` (up to 7, first to last value), `limits` (up to 4 lines) | — | [light theme](../../snapshots/data_light.png) |
| `Table` | `columns` (up to 8), `rows` (up to 100 lists of cell texts; they scroll), `widths` (else equal), `aligns` ("start", "end"), `selected` (-1), `row_h` (36) | `select` (the row index) | [selected row](../../snapshots/data_dark_row3.png) |

## On-screen keyboard

For touch screens without a physical keyboard. The keys go to the focused
field as typed keys (the `key` statement) and the field keeps the focus
(`keep_focus`), so one `Keyboard` or `Keypad` serves every field of the
screen. Show it with `if` while a field is focused, or keep it on screen.

<!-- file: examples/guide/kit-keyboard.gp -->
```gp
// On-screen keyboard and keypad of the kit (docs/guide/kit.md): a touch
// screen without a physical keyboard. The keys go to the focused field.
use "@kit"

screen KitKeyboard {
  size: 800, 480; fill: $bg
  out name: string = "Işık"
  out qty: string = "42"
  event save

  TextField { at: 20, 20; value: name; label: "Operator"; placeholder: "Name"; on change: name = event.value }
  TextField {
    at: 340, 20; w: 160; value: qty; label: "Quantity"
    on change: qty = event.value
    on submit: emit save
  }
  Keypad { at: 540, 20; key_w: 56; key_h: 40 }
  Keyboard { at: 0, 254; layout: "tr" }
}
```

![kit-keyboard.gp](../../snapshots/guide_kit_keyboard.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `Keyboard` | `layout` ("en" QWERTY; "tr" Turkish Q), `w` (800); ⇧ shifts the next letter, "123" switches to digits and symbols | — (sends keys) | [Turkish, shifted](../../snapshots/keyboard_tr_shift.png) |
| `Keypad` | `decimal` (true), `minus` (false), `key_w` (64), `key_h` (52); ⌫ and ↵ (Enter) | — (sends keys) | [keypad](../../snapshots/guide_kit_keyboard.png) |
| `KeyCap` | `label`, `send` (""; else the label), `kind` ("char", "action", "enter", "on"), `w`, `h` (48) | `tap` (the key) | — |

## Display and structure

<!-- file: examples/guide/kit-display.gp -->
```gp
// Display and structure components of the kit (docs/guide/kit.md).
use "@kit"

screen KitDisplay {
  size: 720, 420; fill: $bg
  out tab: int = 0
  out line: int = 1
  in temps: list<float> = [20.5, 21, 21.8, 21.2, 22.4, 23.1, 22.8]

  Tabs { at: 20, 16; labels: ["Overview", "Alarms", "Log"]; current: tab; on change: tab = event.value }
  ProgressBar { at: 20, 80; value: 0.45; label: "Batch" }
  ProgressBar { at: 20, 130; value: 0; label: "Waiting"; busy: true }
  Badge { at: 20, 190; text: "3"; tone: $warn }
  Badge { at: 66, 190; text: "OK" }
  Badge { at: 112, 190; text: "!"; tone: $danger }
  Sparkline { at: 20, 236; values: temps; label: "Temperature"; value: "22.8 °C" }
  Gauge { at: 380, 16; value: 0.62; caption: "Load" }
  Card { at: 380, 186; size: 320, 100; title: "Maintenance due"; body: "Spindle bearings reach their service interval in 3 days." }
  group {
    at: 380, 296; size: 320, 110
    List { items: ["Line 1", "Line 2"]; selected: line; sub: "running"; on select: line = event.value }
  }
}
```

![kit-display.gp](../../snapshots/guide_kit_display.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `ProgressBar` | `value` (0..1, eases in 300 ms), `label`, `busy` (false: a sweeping band) | — | [progress](../../snapshots/display_progress_t150.png) |
| `Gauge` | `value` (0..1, 800 ms), `caption`, `unit` ("%"), `warn` (0.7), `danger` (0.85) | — | [gauges](../../snapshots/display_hover_danger.png) |
| `Sparkline` | `values` (a list of floats), `label`, `value` (a string) | — | [charts](../../snapshots/display_rest.png) |
| `Badge` | `text` (short), `tone` ($accent) | — | [badges](../../snapshots/display_rest.png) |
| `Card` | `title`, `body`; lifts on hover | — | [cards](../../snapshots/display_hover_danger.png) |
| `Tabs` | `labels`, `current`, `width` (120 per tab) | `change` (the index) | [tabs](../../snapshots/display_tab1_focused.png) |
| `List` | `items` ("title" or "title\|subtitle"), `selected` (-1), `sub` (""); fills its parent | `select` (the index) | [lists](../../snapshots/display_list_two.png) |
| `ListRow` | `title`, `sub`, `selected` (one row of a List) | — | — |
| `PageHeader` | `title`, `back` (true) | `back` | [page stacks](../../snapshots/pages_push_t150.png) |

Scrolling is the `scroll` element of the language
([scroll views](../../snapshots/scroll_wheel_300.png)); a page stack is the
screens of a file shown with `ui.show("Line", Transition::Push(300.0))`.

## Overlays

Drawn above the screen (`layer: overlay`), outside the clips of their
parents.

<!-- file: examples/guide/kit-overlay.gp -->
```gp
// Overlays of the kit (docs/guide/kit.md): drawn above the screen.
use "@kit"

screen KitOverlay {
  size: 480, 320; fill: $bg
  out mode: string = "Auto"
  out ask: bool = true
  in saved: bool = true
  event stop

  Dropdown { at: 20, 20; options: ["Auto", "Manual", "Off"]; value: mode; on change: mode = event.value }
  Button { at: 260, 20; label: "Stop"; on click: ask = true }
  Dialog {
    open: ask; title: "Stop the line?"; text: "Running batches finish first."; confirm: "Stop"
    on confirm: {
      ask = false
      emit stop
    }
    on cancel: ask = false
  }
  Toast { message: "Recipe saved"; shown: saved }
}
```

![kit-overlay.gp](../../snapshots/guide_kit_overlay.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `Dialog` | `open`, `title`, `text` (""), `confirm` ("OK"), `cancel` ("Cancel"); the scrim takes the pointer | `confirm`, `cancel` | [dialogs](../../snapshots/overlays_dialog.png) |
| `Toast` | `message`, `shown`, `tone` ($accent); timing out is the app's | `dismiss` | [toasts](../../snapshots/overlays_toast_t125.png) |
| `Dropdown` | `options`, `value`, `placeholder` ("Choose"), `width` (220); Escape or a click elsewhere closes it | `change` (the option) | [dropdowns](../../snapshots/overlays_dropdown_open.png) |

## Themes

The theme tokens: colours `$bg $panel $line $text $dim $accent $on_accent
$warn $danger $shadow $press`; type and shape `$family $radius $radius_sm
$radius_lg $gap $pad $text_sm $text_md $text_lg $text_xl`; motion `$fast
$base $slow` (0 ms in the contrast theme). A theme of your own is a `theme`
block with the same tokens ([reference §8](../ui-language-v0.md)); the app
switches with `ui.set_theme("light", 300.0)` (colours move over 300 ms).

| dark | light | contrast |
| --- | --- | --- |
| ![dark](../../snapshots/themes_gallery_dark.png) | ![light](../../snapshots/themes_gallery_light.png) | ![contrast](../../snapshots/themes_gallery_contrast.png) |
