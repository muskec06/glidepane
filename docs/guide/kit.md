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
| `TextField` | `value`, `label` (""), `placeholder` (""), `error` (""), `disabled`, `secret` (a password: dots, no copy) | `change` (the text, on every edit; store it), `submit` (Enter) | [text fields](../../snapshots/fields_typed_error.png) |
| `Tooltip` | `text`, `shown` (put it inside the control; `tip` on IconButton) | — | [tooltips](../../snapshots/overlays_tooltip.png) |
| `Icon` | `name` (a built-in icon, see Buttons and icons) or `d`, `tone` ($text), `size` (24) | — | — |

## Buttons and icons

<!-- file: examples/guide/kit-buttons.gp -->
```gp
// Buttons and icons of the kit: icon + label, danger, large
// (gloves, kiosks), HoldButton for actions that must not happen by accident,
// Segmented choices and TileButtons. Icons: icon("name"), docs/guide/kit.md.
use "@kit"
screen Buttons {
  size: 800, 480; fill: $bg
  out stops: int = 0
  out mode: int = 1
  column {
    at: 24, 24; gap: 16
    row {
      gap: 12
      Button { label: "Start"; kind: "primary"; icon: "play" }
      Button { label: "Settings"; icon: "settings" }
      Button { label: "Delete"; kind: "danger"; icon: "trash-2" }
      Button { icon: "power"; size: 40, 40 }
      Button { label: "Plain" }
    }
    row {
      gap: 12
      Button { label: "Start"; kind: "primary"; icon: "play"; large: true }
      HoldButton { label: "Stop"; icon: "circle-stop"; large: true; on confirm: stops = stops + 1 }
      HoldButton { label: "Open door"; icon: "door-open" }
    }
    Segmented { items: ["Auto", "Heat", "Cool", "Off"]; icons: ["refresh-cw", "flame", "snowflake", "power"]; selected: mode; on select: mode = event.value }
    Segmented { items: ["S", "M", "L"]; selected: 2; large: true }
    row {
      gap: 12
      TileButton { label: "Living room"; icon: "lightbulb"; value: "80%"; on: true }
      TileButton { label: "Blinds"; icon: "blinds"; value: "Open" }
      TileButton { label: "Heating"; icon: "heater"; value: "21.5 °C" }
    }
  }
}
```

![kit-buttons.gp](../../snapshots/guide_kit_buttons.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `Button` | also `icon` (""; a built-in icon before the label), `large` (false; 176 x 64 for gloves and kiosks); `kind` "danger"; `label` may be empty for an icon-only button | `click` | [buttons](../../snapshots/buttons_dark.png) |
| `HoldButton` | `label`, `icon` (""), `time` (1500ms), `hint` ("Hold"; shown while pressed), `disabled`, `large` | `confirm` (held for `time`, by touch or with Enter or Space held while it has the focus; a shorter press, or leaving the button, does nothing) | [buttons](../../snapshots/buttons_light.png) |
| `Segmented` | `items` (list of labels), `selected` (0), `icons` ([]), `disabled`, `large` | `select` (the index) | [buttons](../../snapshots/buttons_contrast.png) |
| `TileButton` | `label`, `icon` (""), `value` (""), `on` (false; drawn active), `disabled` | `click` | [buttons](../../snapshots/buttons_dark.png) |
| `Icon` | `name` (a built-in icon) or `d` (a path), `tone` ($text), `size` (24) | — | — |

**Built-in icons.** `icon("name")` is a path value and `Icon { name: "..." }`
draws one; an unknown name is a load error with the closest name as a hint.
89 icons from [Lucide](https://lucide.dev) (ISC licence, some
derived from Feather, MIT; crates/glidepane-lang/LICENSE-lucide), chosen for
device screens: `activity`, `arrow-left`, `ban`, `bath`, `battery-charging`, `bed`, `bell`, `bell-off`, `blinds`, `calendar`, `camera`, `car`, `check`, `chevron-down`, `chevron-left`, `chevron-right`, `chevron-up`, `circle-alert`, `circle-check`, `circle-stop`, `circle-x`, `clock`, `coffee`, `cooking-pot`, `cpu`, `cup-soda`, `door-closed`, `door-open`, `droplet`, `droplets`, `factory`, `fan`, `flame`, `gauge`, `hand`, `heater`, `history`, `house`, `info`, `leaf`, `lightbulb`, `lightbulb-off`, `list`, `lock`, `lock-open`, `menu`, `mic`, `mic-off`, `milk`, `minus`, `moon`, `pause`, `pencil`, `phone`, `phone-call`, `phone-off`, `play`, `plug`, `plug-zap`, `plus`, `power`, `refresh-cw`, `rotate-ccw`, `search`, `settings`, `shield-alert`, `shower-head`, `sliders-horizontal`, `snowflake`, `sofa`, `square`, `sun`, `thermometer`, `timer`, `trash-2`, `triangle-alert`, `tv`, `user`, `users`, `video`, `volume-2`, `volume-x`, `waves`, `wifi`, `wifi-off`, `wind`, `wrench`, `x`, `zap`.

**Holding.** Any element can take `on hold`: it runs once when the element
has been pressed for `hold` (default 600 ms) with the pointer still on it.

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

## HMI controls

Controls of device screens: navigation, set points, times, dates, status
lights and alarms. Values are plain numbers the app reads with `Ui::get`:
a time is minutes since midnight, a date is `yyyymmdd`.

<!-- file: examples/guide/kit-hmi.gp -->
```gp
// HMI controls of the kit (docs/guide/kit.md): navigation, values, time,
// date, status lights and alarms.
use "@kit"

screen KitHmi {
  size: 800, 480; fill: $bg
  out page: int = 0
  out speed: float = 1200
  out start: int = 450
  out day: int = 20261212
  out banner: bool = true
  in alarms: list<list<string>> = [
    ["alarm", "14:02", "Oven 2 over temperature", ""],
    ["warn", "13:55", "Filter due in 2 days", "acked"],
    ["ok", "13:40", "Door 3 closed", ""]
  ]
  event ack

  SideNav {
    at: 0, 52; size: 180, 428; current: page; on select: page = event.value
    items: ["Overview", "Recipes", "Alarms", "Settings"]
    icons: ["M4 12 L12 4 L20 12 M6 10 L6 20 L18 20 L18 10", "M5 4 L19 4 L19 20 L5 20 Z M9 9 L15 9 M9 13 L15 13", "M12 3 L22 20 L2 20 Z M12 10 L12 14", "M12 8 A4 4 0 1 0 12 16 A4 4 0 1 0 12 8"]
  }
  AlarmBanner { text: "Oven 2 over temperature"; time: "14:02"; shown: banner; on ack: banner = false }
  Stepper { at: 204, 72; label: "Spindle speed"; value: speed; min: 0; max: 3000; step: 100; unit: "rpm"; on change: speed = event.value }
  TimePicker { at: 204, 152; label: "Shift start"; value: start; minute_step: 15; on change: start = event.value }
  DatePicker { at: 424, 152; label: "Batch date"; value: day; on change: day = event.value }
  row {
    at: 424, 72; gap: 18
    StatusLamp { state: "ok"; label: "Line 1" }
    StatusLamp { state: "warn"; label: "Line 2" }
    Spinner { size: 24 }
  }
  StatusLamp { at: 424, 112; state: "off"; label: "Line 3 idle" }
  AlarmList { at: 204, 310; size: 576, 150; items: alarms; on ack: emit ack }
}
```

![kit-hmi.gp](../../snapshots/guide_kit_hmi.png)

| Component | Properties (default) | Events | Picture |
| --- | --- | --- | --- |
| `Stepper` | `value`, `min` (0), `max` (100), `step` (1), `decimals` (0), `label`, `unit` (""), `disabled`; arrows, Home, End when focused | `change` (the value) | [light theme](../../snapshots/hmi_light.png) |
| `TimePicker` | `value` (minutes since midnight), `label`, `minute_step` (1), `disabled`; hours and minutes wrap; ArrowUp/Down step the minutes | `change` (minutes) | [contrast theme](../../snapshots/hmi_contrast.png) |
| `DatePicker` | `value` (yyyymmdd), `label`, `min_year` (2000), `max_year` (2099), `months` (English short names), `disabled`; days wrap in the month, month ends and leap years are kept | `change` (yyyymmdd) | [dark theme](../../snapshots/hmi_dark.png) |
| `SideNav` | `items` (up to 12), `icons` (svg path strings), `current` (0) | `select` (the index) | — |
| `StatusLamp` | `state` ("off", "ok", "warn", "alarm"), `label` (""), `blink` (false) | — | — |
| `Spinner` | `size` (32), `tone` ($accent); one turn every 900 ms | — | — |
| `AlarmBanner` | `text`, `shown`, `severity` ("alarm", "warn"), `time` (""), `ack` ("Acknowledge"); across the top, above everything | `ack` | — |
| `AlarmList` | `items` (up to 50 of [severity, time, text, state]; state "acked" stops the blinking), `ack` ("Ack") | `ack` (the row index) | — |
| `StepButton` | `d`, `disabled`, `w`, `h` (40); the buttons of the three above | `tap` | — |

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
  Ring { at: 570, 24; value: 0.7; size: 130; thickness: 12; start: 135; sweep: 270; label: "21.5"; caption: "°C" }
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
| `Ring` | `value` (0..1, 600 ms), `size` (160), `thickness` (12), `start` (-90: 12 o'clock) and `sweep` (360) in degrees, `tone` ($accent), `track` ($line), `label` (middle), `caption` (under it); children are drawn on top | — | [display](../../snapshots/guide_kit_display.png) |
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
