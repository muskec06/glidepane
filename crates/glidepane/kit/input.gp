// Glidepane kit v0: input components (phase-2/02a). Needs a theme with the
// tokens of theme.gp (colours, radius, gap, type, motion; phase-2/04).

component Icon(d: path, tone: color = $text, size: float = 24) group {
  size: size, size; scale: size / 24; origin: 0, 0
  path { d: d; stroke: 2 tone round }
}

// Focusable controls take Tab and click focus and show a ring while focused;
// Enter and Space click them.

// kind: primary, secondary or ghost. `on click` where it is used.
component Button(label: string, kind: string = "secondary", disabled: bool = false) rect {
  prop down: bool = pressed && !disabled
  prop over: bool = hovered && !disabled
  prop main: bool = kind == "primary"
  prop plain: color = kind == "ghost" ? (down ? $press : over ? $panel : transparent) : (down ? $press : over ? lighter($panel, 6%) : $panel)
  size: 112, 40; radius: $radius; input: !disabled; focusable: !disabled
  border: (focused ? 2 : 1) (focused ? $text : main || kind == "ghost" ? transparent : (over ? $dim : $line))
  fill: disabled ? $panel : main ? (down ? darker($accent, 25%) : over ? lighter($accent, 10%) : $accent) : plain
  animate fill: $fast
  text label {
    w: fill; h: fill; align: center center; font: $text_md 600
    color: disabled ? $line : main ? $on_accent : kind == "ghost" ? $accent : $text
  }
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
