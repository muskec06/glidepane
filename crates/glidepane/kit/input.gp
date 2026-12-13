// Glidepane kit v0: input components (phase-2/02a). Needs a theme with the
// tokens of theme.gp (colours, radius, gap, type, motion; phase-2/04).

// A line icon on a 24 x 24 grid: `name` of a built-in icon (Lucide, see
// docs/guide/kit.md) or a path `d`.
component Icon(d: path = svg(""), name: string = "", tone: color = $text, size: float = 24) group {
  size: size, size; scale: size / 24; origin: 0, 0
  path { d: name != "" ? icon(name) : d; stroke: 2 tone round }
}

// Focusable controls take Tab and click focus and show a ring while focused;
// Enter and Space click them.

// kind: primary, secondary, ghost or danger; `icon`: a built-in icon before
// the label (either may be empty); `large`: 64 px high, for gloves and
// kiosks. `on click` where it is used.
component Button(label: string = "", kind: string = "secondary", disabled: bool = false, icon: string = "", large: bool = false) rect {
  prop down: bool = pressed && !disabled
  prop over: bool = hovered && !disabled
  prop main: bool = kind == "primary" || kind == "danger"
  prop base: color = kind == "danger" ? $danger : $accent
  prop plain: color = kind == "ghost" ? (down ? $press : over ? $panel : transparent) : (down ? $press : over ? lighter($panel, 6%) : $panel)
  prop tone: color = disabled ? $line : main ? $on_accent : kind == "ghost" ? $accent : $text
  size: large ? 176 : 112, large ? 64 : 40; radius: $radius; input: !disabled; focusable: !disabled
  border: (focused ? 2 : 1) (focused ? $text : main || kind == "ghost" ? transparent : (over ? $dim : $line))
  fill: disabled ? $panel : main ? (down ? darker(base, 25%) : over ? lighter(base, 10%) : base) : plain
  animate fill: $fast
  if icon == "" {
    text label { w: fill; h: fill; align: center center; font: (large ? $text_lg : $text_md) 600; color: tone }
  }
  if icon != "" {
    row {
      w: fill; h: fill; align: center center; gap: large ? 10 : 8
      Icon { name: icon; size: large ? 26 : 18; tone: tone }
      if label != "" {
        text label { font: (large ? $text_lg : $text_md) 600; color: tone }
      }
    }
  }
}

// Press and hold for `time` to confirm what must not happen by accident
// (stop a machine, open a door, delete): a fill grows while it is held and
// `confirm` is sent when it is full; a shorter press does nothing.
// `on confirm` where it is used.
component HoldButton(label: string, icon: string = "", time: duration = 1500ms, disabled: bool = false, large: bool = false, hint: string = "Hold") rect {
  event confirm
  prop down: bool = pressed && !disabled
  prop p: float = down ? 1 : 0
  animate p: time linear
  prop tone: color = disabled ? $line : $text
  size: large ? 176 : 136, large ? 64 : 40; radius: $radius; input: !disabled; focusable: !disabled
  hold: time
  on hold: emit confirm
  fill: disabled ? $panel : hovered ? lighter($panel, 6%) : $panel
  border: (focused ? 2 : 1) (disabled ? $line : focused ? $text : $danger)
  rect { at: 0, 0; size: down ? parent.w * p : 0, parent.h; radius: $radius; fill: alpha($danger, 0.45); input: false }
  row {
    w: fill; h: fill; align: center center; gap: large ? 10 : 8
    if icon != "" {
      Icon { name: icon; size: large ? 26 : 18; tone: disabled ? $line : $danger }
    }
    text down ? hint : label { font: (large ? $text_lg : $text_md) 600; color: tone }
  }
}

// One choice of a few (modes, sizes, speeds); `icons`: optional built-in
// icons, one per item. `on select: x = event.value` gets the index.
component Segmented(items: list<string>, selected: int = 0, icons: list<string> = [], disabled: bool = false, large: bool = false) rect {
  event select
  prop iw: float = large ? 120 : 96
  prop ih: float = large ? 58 : 34
  size: len(items) * (iw + 3) + 3, ih + 6; radius: $radius; fill: $panel; border: 1 $line
  row {
    at: 3, 3; gap: 3
    repeat item, i in items {
      rect {
        size: iw, ih; radius: $radius_sm; input: !disabled; focusable: !disabled
        fill: i == selected ? (disabled ? $line : $accent) : pressed ? $press : hovered && !disabled ? alpha($line, 0.5) : transparent
        border: focused ? 2 : 0 $text
        animate fill: $fast
        on click: emit select(i)
        row {
          w: fill; h: fill; align: center center; gap: 6
          if i < len(icons) {
            Icon { name: icons[i]; size: large ? 22 : 16; tone: i == selected ? $on_accent : disabled ? $line : $text }
          }
          text item { font: (large ? $text_md : $text_sm) 600; color: i == selected ? $on_accent : disabled ? $line : $text }
        }
      }
    }
  }
}

// A big touch button: an icon, a label and a value (a room's light, a
// product, a scene); `on`: shown active. `on click` where it is used.
component TileButton(label: string, icon: string = "", value: string = "", on: bool = false, disabled: bool = false) rect {
  prop tone: color = disabled ? $line : on ? $on_accent : $text
  size: 168, 112; radius: $radius_lg; input: !disabled; focusable: !disabled
  fill: disabled ? $panel : on ? (pressed ? darker($accent, 20%) : $accent) : pressed ? $press : hovered ? lighter($panel, 6%) : $panel
  border: (focused ? 2 : 1) (focused ? $text : on ? transparent : $line)
  animate fill: $base
  if icon != "" {
    Icon { at: 16, 16; name: icon; size: 30; tone: tone }
  }
  text value { at: 64, 20; w: parent.w - 80; align: end; font: $text_md 600; color: on ? $on_accent : $dim }
  text label { at: 16, parent.h - 36; w: parent.w - 32; font: $text_md 600; color: tone }
}

// A label above a control while `shown` (put it inside the control):
// fades in after 500 ms, out in 100 ms; drawn above everything.
component Tooltip(text: string, shown: bool) group {
  size: 0, 0
  prop tw: float = len(text) * 7 + 20
  if shown {
    rect {
      layer: overlay; input: false
      at: -tw / 2, -34; size: tw, 26; radius: 6; fill: $text
      enter: fade 100ms, delay 500ms
      leave: fade 100ms
      text text { w: fill; h: fill; align: center center; color: $bg; font: $text_sm 500 }
    }
  }
}

// `tip`: a tooltip on hover.
component IconButton(d: path, disabled: bool = false, tip: string = "") rect {
  size: 40, 40; radius: 20; input: !disabled; focusable: !disabled
  border: (focused ? 2 : 1) (focused ? $text : $line)
  fill: disabled ? transparent : pressed ? $line : hovered ? $panel : transparent
  animate fill: $fast
  Icon { at: 10, 10; d: d; size: 20; tone: disabled ? $line : $text }
  Tooltip { at: 20, 0; text: tip; shown: hovered && tip != "" }
}

// `on change: x = event.value` gets the new state.
component Toggle(on: bool, label: string = "", disabled: bool = false) row {
  event change
  prop kx: float = on ? 22 : 2
  animate kx: spring(snappy)
  gap: $gap; align: start center; input: !disabled; focusable: !disabled
  on click: emit change(!on)
  rect {
    size: 44, 24; radius: 12; fill: disabled ? $panel : on ? $accent : $line
    animate fill: $base
    if focused { rect { at: -4, -4; size: parent.w + 8, parent.h + 8; radius: 16; border: 2 $text; input: false } }
    rect { at: kx, 2; size: 20, 20; radius: 10; fill: disabled ? $line : on ? $on_accent : $dim }
  }
  text label { font: $text_md; color: disabled ? $dim : $text }
}

component Checkbox(checked: bool, label: string, disabled: bool = false) row {
  event change
  h: 24; gap: $gap; align: start center; input: !disabled; focusable: !disabled
  on click: emit change(!checked)
  rect {
    size: 20, 20; radius: 5; fill: checked ? (disabled ? $line : $accent) : transparent
    border: 2 (checked ? (disabled ? $line : $accent) : hovered ? $text : $dim)
    animate fill: $fast
    if focused { rect { at: -4, -4; size: parent.w + 8, parent.h + 8; radius: $radius_sm; border: 2 $text; input: false } }
    if checked { Icon { at: 2, 2; d: svg("M5 12 L10 17 L19 7"); tone: $on_accent; size: 16 } }
  }
  text label { font: $text_md; color: disabled ? $dim : $text }
}

// `on select` where it is used; the group's choice decides `selected`.
component Radio(selected: bool, label: string, disabled: bool = false) row {
  event select
  h: 24; gap: $gap; align: start center; input: !disabled; focusable: !disabled
  on click: emit select
  rect {
    size: 20, 20; radius: 10; fill: transparent
    border: 2 (selected ? (disabled ? $line : $accent) : hovered ? $text : $dim)
    if focused { rect { at: -4, -4; size: parent.w + 8, parent.h + 8; radius: 14; border: 2 $text; input: false } }
    if selected { rect { at: 5, 5; size: 10, 10; radius: 5; fill: disabled ? $line : $accent; enter: scale 0.4 $fast } }
  }
  text label { font: $text_md; color: disabled ? $dim : $text }
}

// value 0..1; `on change: x = event.value` while pressing and dragging, and
// on the arrow keys (5 % a step), Home and End when focused.
component Slider(value: float, label: string, disabled: bool = false) group {
  event change
  size: 300, 44; input: !disabled; focusable: !disabled
  on press: emit change(clamp(event.x / w, 0, 1))
  on drag: emit change(clamp(event.x / w, 0, 1))
  on key: emit change(event.key == "Home" ? 0 : event.key == "End" ? 1 : clamp(v + (event.key == "ArrowRight" || event.key == "ArrowUp" ? 0.05 : event.key == "ArrowLeft" || event.key == "ArrowDown" ? -0.05 : 0), 0, 1))
  prop v: float = clamp(value, 0, 1)
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  text "{round(v * 100)} %" { at: parent.w - 60, 0; w: 60; align: end; font: $text_sm 600 }
  rect { at: 0, 28; size: parent.w, 4; radius: 2; fill: $line }
  rect { at: 0, 28; size: parent.w * v, 4; radius: 2; fill: disabled ? $dim : $accent }
  if pressed { rect { at: parent.w * v - 14, 16; size: 28, 28; radius: 14; fill: alpha($accent, 0.25); enter: fade 100ms } }
  rect { at: parent.w * v - 8, 22; size: 16, 16; radius: 8; fill: disabled ? $dim : $text }
  if focused { rect { at: parent.w * v - 12, 18; size: 24, 24; radius: 12; border: 2 $accent; input: false } }
}

// One line of text. `on change: x = event.value` on every edit (the field
// shows `value`, so the handler must store it); `on submit` on Enter.
component TextField(value: string, label: string = "", placeholder: string = "", error: string = "", disabled: bool = false) group {
  event change
  event submit
  size: 300, 74
  prop tone: color = error != "" ? $danger : focused ? $accent : hovered && !disabled ? $dim : $line
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  rect {
    at: 0, 18; size: parent.w, 38; radius: $radius_sm; fill: disabled ? transparent : $panel; border: (focused ? 2 : 1) tone
    field value {
      at: 12, 0; size: parent.w - 24, parent.h; placeholder: placeholder; color: disabled ? $dim : $text
      input: !disabled; focusable: !disabled
      on change: emit change(event.value)
      on submit: emit submit(event.value)
    }
  }
  if error != "" { text error { at: 0, 60; color: $danger; font: $text_sm; enter: fade $base } }
}

// One key of Keypad and Keyboard. `on tap` gets `send` (else the label).
// A press leaves the keyboard focus on the text field. kind: "char",
// "action" (smaller label), "enter" (accent), "on" (a latched key: shift).
component KeyCap(label: string, send: string = "", kind: string = "char", w: float = 48, h: float = 48) rect {
  event tap
  prop main: bool = kind == "enter"
  prop latched: bool = kind == "on"
  size: w, h; radius: $radius_sm; input: true; keep_focus: true
  fill: main ? (pressed ? darker($accent, 25%) : $accent) : (pressed ? $press : $panel)
  border: (latched ? 2 : 1) (main ? transparent : latched ? $accent : $line)
  animate fill: $fast
  on click: emit tap(send != "" ? send : label)
  text label {
    w: fill; h: fill; align: center center
    font: (kind == "char" ? $text_lg : $text_md) 500
    color: main ? $on_accent : latched ? $accent : $text
  }
}

// Digits for the focused text field: the keys go to it as typed keys and it
// keeps the focus. `decimal`: a "." key; `minus`: a "-" key; Enter submits.
component Keypad(decimal: bool = true, minus: bool = false, key_w: float = 64, key_h: float = 52) group {
  prop g: float = 8
  size: key_w * 4 + g * 3, key_h * 4 + g * 3
  input: true; keep_focus: true
  repeat k, i in ["7", "8", "9", "4", "5", "6", "1", "2", "3"] {
    KeyCap { at: (i % 3) * (key_w + g), floor(i / 3) * (key_h + g); w: key_w; h: key_h; label: k; on tap: key event.value }
  }
  if decimal {
    KeyCap { at: 0, (key_h + g) * 3; w: key_w; h: key_h; label: "."; on tap: key event.value }
  }
  KeyCap { at: key_w + g, (key_h + g) * 3; w: key_w; h: key_h; label: "0"; on tap: key event.value }
  if minus {
    KeyCap { at: (key_w + g) * 2, (key_h + g) * 3; w: key_w; h: key_h; label: "-"; on tap: key event.value }
  }
  KeyCap { at: (key_w + g) * 3, 0; w: key_w; h: key_h; label: "⌫"; send: "Backspace"; kind: "action"; on tap: key event.value }
  KeyCap { at: (key_w + g) * 3, key_h + g; w: key_w; h: key_h * 3 + g * 2; label: "↵"; send: "Enter"; kind: "enter"; on tap: key event.value }
}

// Letters, digits and symbols for the focused text field (as Keypad).
// layout: "en" (QWERTY) or "tr" (Turkish Q); ⇧ shifts the next letter,
// "123" switches to digits and symbols. Show it with `if` while typing.
component Keyboard(layout: string = "en", w: float = 800) group {
  prop shift: bool = false
  prop page: int = 0
  prop tr: bool = layout == "tr"
  prop g: float = 6
  prop kw: float = (w - 16 - g * ((tr ? 12 : 10) - 1)) / (tr ? 12 : 10)
  prop kh: float = 46
  prop r1: list<string> = (page == 1 ? ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
    : tr ? (shift ? ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "Ğ", "Ü"] : ["q", "w", "e", "r", "t", "y", "u", "ı", "o", "p", "ğ", "ü"])
    : (shift ? ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"] : ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"]))
  prop r2: list<string> = (page == 1 ? ["-", "/", ":", ";", "(", ")", "€", "&", "@"]
    : tr ? (shift ? ["A", "S", "D", "F", "G", "H", "J", "K", "L", "Ş", "İ"] : ["a", "s", "d", "f", "g", "h", "j", "k", "l", "ş", "i"])
    : (shift ? ["A", "S", "D", "F", "G", "H", "J", "K", "L"] : ["a", "s", "d", "f", "g", "h", "j", "k", "l"]))
  prop r3: list<string> = (page == 1 ? [".", ",", "?", "!", "'", "%", "+"]
    : tr ? (shift ? ["Z", "X", "C", "V", "B", "N", "M", "Ö", "Ç"] : ["z", "x", "c", "v", "b", "n", "m", "ö", "ç"])
    : (shift ? ["Z", "X", "C", "V", "B", "N", "M"] : ["z", "x", "c", "v", "b", "n", "m"]))
  size: w, kh * 4 + g * 3 + 16
  input: true; keep_focus: true
  rect { w: fill; h: fill; fill: $bg; border: 1 $line }
  repeat k, i in r1 {
    KeyCap { at: 8 + (w - 16 - len(r1) * kw - (len(r1) - 1) * g) / 2 + i * (kw + g), 8; w: kw; h: kh; label: k; on tap: { key event.value; shift = false } }
  }
  repeat k, i in r2 {
    KeyCap { at: 8 + (w - 16 - len(r2) * kw - (len(r2) - 1) * g) / 2 + i * (kw + g), 8 + kh + g; w: kw; h: kh; label: k; on tap: { key event.value; shift = false } }
  }
  repeat k, i in r3 {
    KeyCap { at: 8 + (w - 16 - len(r3) * kw - (len(r3) - 1) * g) / 2 + i * (kw + g), 8 + (kh + g) * 2; w: kw; h: kh; label: k; on tap: { key event.value; shift = false } }
  }
  KeyCap {
    at: 8, 8 + (kh + g) * 2; w: kw * 1.5; h: kh; label: "⇧"; kind: shift ? "on" : "action"
    on tap: shift = !shift
  }
  KeyCap { at: w - 8 - kw * 1.5, 8 + (kh + g) * 2; w: kw * 1.5; h: kh; label: "⌫"; send: "Backspace"; kind: "action"; on tap: key event.value }
  KeyCap {
    at: 8, 8 + (kh + g) * 3; w: kw * 1.5; h: kh; label: page == 1 ? "ABC" : "123"; send: "page"; kind: "action"
    on tap: page = 1 - page
  }
  KeyCap { at: 8 + kw * 1.5 + g, 8 + (kh + g) * 3; w: w - 16 - kw * 3.5 - g * 2; h: kh; label: tr ? "boşluk" : "space"; send: " "; kind: "action"; on tap: key event.value }
  KeyCap { at: w - 8 - kw * 2, 8 + (kh + g) * 3; w: kw * 2; h: kh; label: "↵"; send: "Enter"; kind: "enter"; on tap: key event.value }
}

// A press area with a chevron or sign: the buttons of Stepper and the
// pickers. `on tap` where it is used.
component StepButton(d: path, disabled: bool = false, w: float = 40, h: float = 40) rect {
  event tap
  size: w, h; radius: $radius_sm; input: !disabled
  fill: pressed && !disabled ? $press : hovered && !disabled ? alpha($line, 0.5) : transparent
  animate fill: $fast
  on click: emit tap
  Icon { at: (w - 24) / 2, (h - 24) / 2; d: d; tone: disabled ? $line : $text }
}

// A number between `min` and `max` in steps of `step`: − and + buttons,
// ArrowUp/Right and ArrowDown/Left when focused, Home and End.
// `on change: x = event.value`.
component Stepper(value: float, min: float = 0, max: float = 100, step: float = 1, decimals: int = 0, label: string = "", unit: string = "", disabled: bool = false) group {
  event change
  size: 200, 60; input: !disabled; focusable: !disabled
  on key: emit change(event.key == "Home" ? min : event.key == "End" ? max : clamp(value + (event.key == "ArrowRight" || event.key == "ArrowUp" ? step : event.key == "ArrowLeft" || event.key == "ArrowDown" ? -step : 0), min, max))
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  rect {
    at: 0, 18; size: parent.w, 42; radius: $radius_sm; fill: disabled ? transparent : $panel
    border: (focused ? 2 : 1) (focused ? $accent : $line)
    StepButton { at: 1, 1; d: svg("M6 12 L18 12"); disabled: disabled || value <= min; on tap: emit change(clamp(value - step, min, max)) }
    text (decimals <= 0 ? "{value:.0} {unit}" : decimals == 1 ? "{value:.1} {unit}" : "{value:.2} {unit}") {
      at: 44, 0; size: parent.w - 88, parent.h; align: center center; font: $text_lg 600; color: disabled ? $dim : $text
    }
    StepButton { at: parent.w - 41, 1; d: svg("M6 12 L18 12 M12 6 L12 18"); disabled: disabled || value >= max; on tap: emit change(clamp(value + step, min, max)) }
  }
}

// A time of day: `value` in minutes since midnight (0..1439); hours and
// minutes wrap around. ArrowUp/ArrowDown change the minutes when focused.
// `on change: t = event.value` (hours: floor(t / 60), minutes: t % 60).
component TimePicker(value: int, label: string = "", minute_step: int = 1, disabled: bool = false) group {
  event change
  prop hh: int = floor(value / 60) % 24
  prop mm: int = value % 60
  prop up: int = hh * 60 + (mm + minute_step) % 60
  prop down: int = hh * 60 + (mm + 60 - minute_step % 60) % 60
  size: 200, 140; input: !disabled; focusable: !disabled
  on key: emit change(event.key == "ArrowUp" ? up : event.key == "ArrowDown" ? down : value)
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  rect {
    at: 0, 18; size: parent.w, 122; radius: $radius_sm; fill: disabled ? transparent : $panel
    border: (focused ? 2 : 1) (focused ? $accent : $line)
    StepButton { at: 20, 4; w: 64; h: 32; d: svg("M6 15 L12 9 L18 15"); disabled: disabled; on tap: emit change(((hh + 1) % 24) * 60 + mm) }
    StepButton { at: parent.w - 84, 4; w: 64; h: 32; d: svg("M6 15 L12 9 L18 15"); disabled: disabled; on tap: emit change(up) }
    text (hh < 10 ? "0{hh}" : "{hh}") { at: 20, 38; size: 64, 46; align: center center; font: $text_xl 600; color: disabled ? $dim : $text }
    text ":" { at: 84, 38; size: parent.w - 168, 46; align: center center; font: $text_xl 600; color: $dim }
    text (mm < 10 ? "0{mm}" : "{mm}") { at: parent.w - 84, 38; size: 64, 46; align: center center; font: $text_xl 600; color: disabled ? $dim : $text }
    StepButton { at: 20, 86; w: 64; h: 32; d: svg("M6 9 L12 15 L18 9"); disabled: disabled; on tap: emit change(((hh + 23) % 24) * 60 + mm) }
    StepButton { at: parent.w - 84, 86; w: 64; h: 32; d: svg("M6 9 L12 15 L18 9"); disabled: disabled; on tap: emit change(down) }
  }
}

// A date: `value` as yyyymmdd (20261212). Day, month and year each step up
// and down; days wrap within the month, a day past the new month's end is
// moved back to it (31 Jan + 1 month: 28 or 29 Feb). `months`: the names.
// ArrowUp/ArrowDown change the day when focused. `on change: d = event.value`.
component DatePicker(value: int, label: string = "", min_year: int = 2000, max_year: int = 2099, months: list<string> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], disabled: bool = false) group {
  event change
  prop y: int = floor(value / 10000)
  prop m: int = clamp(floor(value / 100) % 100, 1, 12)
  prop d: int = clamp(value % 100, 1, 31)
  prop leap: bool = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
  prop dim: int = m == 2 ? (leap ? 29 : 28) : m == 4 || m == 6 || m == 9 || m == 11 ? 30 : 31
  prop mu: int = m % 12 + 1
  prop md: int = (m + 10) % 12 + 1
  prop dim_u: int = mu == 2 ? (leap ? 29 : 28) : mu == 4 || mu == 6 || mu == 9 || mu == 11 ? 30 : 31
  prop dim_d: int = md == 2 ? (leap ? 29 : 28) : md == 4 || md == 6 || md == 9 || md == 11 ? 30 : 31
  prop feb_u: int = (y + 1) % 4 == 0 && ((y + 1) % 100 != 0 || (y + 1) % 400 == 0) ? 29 : 28
  prop feb_d: int = (y - 1) % 4 == 0 && ((y - 1) % 100 != 0 || (y - 1) % 400 == 0) ? 29 : 28
  prop day_up: int = y * 10000 + m * 100 + d % dim + 1
  prop day_down: int = y * 10000 + m * 100 + (d + dim - 2) % dim + 1
  size: 280, 140; input: !disabled; focusable: !disabled
  on key: emit change(event.key == "ArrowUp" ? day_up : event.key == "ArrowDown" ? day_down : value)
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  rect {
    at: 0, 18; size: parent.w, 122; radius: $radius_sm; fill: disabled ? transparent : $panel
    border: (focused ? 2 : 1) (focused ? $accent : $line)
    StepButton { at: 12, 4; w: 64; h: 32; d: svg("M6 15 L12 9 L18 15"); disabled: disabled; on tap: emit change(day_up) }
    StepButton { at: 88, 4; w: 80; h: 32; d: svg("M6 15 L12 9 L18 15"); disabled: disabled
      on tap: emit change((m == 12 ? (y + 1 > max_year ? min_year : y + 1) : y) * 10000 + mu * 100 + min(d, mu == 2 && m == 12 ? feb_u : dim_u)) }
    StepButton { at: 180, 4; w: 88; h: 32; d: svg("M6 15 L12 9 L18 15"); disabled: disabled || y >= max_year
      on tap: emit change((y + 1) * 10000 + m * 100 + (m == 2 ? min(d, feb_u) : d)) }
    text (d < 10 ? "0{d}" : "{d}") { at: 12, 38; size: 64, 46; align: center center; font: $text_xl 600; color: disabled ? $dim : $text }
    text months[m - 1] { at: 88, 38; size: 80, 46; align: center center; font: $text_lg 600; color: disabled ? $dim : $text }
    text "{y}" { at: 180, 38; size: 88, 46; align: center center; font: $text_lg 600; color: disabled ? $dim : $text }
    StepButton { at: 12, 86; w: 64; h: 32; d: svg("M6 9 L12 15 L18 9"); disabled: disabled; on tap: emit change(day_down) }
    StepButton { at: 88, 86; w: 80; h: 32; d: svg("M6 9 L12 15 L18 9"); disabled: disabled
      on tap: emit change((m == 1 ? (y - 1 < min_year ? max_year : y - 1) : y) * 10000 + md * 100 + min(d, md == 2 && m == 1 ? feb_d : dim_d)) }
    StepButton { at: 180, 86; w: 88; h: 32; d: svg("M6 9 L12 15 L18 9"); disabled: disabled || y <= min_year
      on tap: emit change((y - 1) * 10000 + m * 100 + (m == 2 ? min(d, feb_d) : d)) }
  }
}

// Navigation down the side of a screen: up to 12 items with an icon each
// (`icons`: svg path strings on a 24 px grid, may be fewer), the current one
// marked. `on select: page = event.value`.
component SideNav(items: list<string>, icons: list<string> = [], current: int = 0) rect {
  event select
  size: 200, 400; fill: $panel; border: 1 $line
  repeat i in 12 {
    if i < len(items) {
      rect {
        at: 8, 8 + i * 48; size: parent.w - 16, 44; radius: $radius_sm; input: true; focusable: true
        fill: i == current ? alpha($accent, 0.16) : pressed ? $press : hovered ? alpha($line, 0.5) : transparent
        border: focused ? 2 : 0 $accent
        animate fill: $fast
        on click: emit select(i)
        rect { at: 0, 10; size: 3, 24; radius: 2; fill: i == current ? $accent : transparent }
        if i < len(icons) {
          Icon { at: 14, 10; d: svg(icons[i]); tone: i == current ? $accent : $dim }
        }
        text items[i] { at: i < len(icons) ? 50 : 16, 0; size: parent.w - 60, 44; align: start center; font: $text_md (i == current ? 600 : 500); color: i == current ? $text : $dim }
      }
    }
  }
}
