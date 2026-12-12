// Mock-ups of the Phase 2 kit (dev/steps/phase-2/01-kit-design.md): each
// component as v0 can draw it today, one screen per component showing its
// states. `state` parameters force a look for the pictures; the real
// components take hover, press and focus from input. Not the kit itself.
use "@kit/theme.gp"

// icons: 24x24 strokes
component Icon(d: path, tone: color = $text, size: float = 24) group {
  size: size, size; scale: size / 24; origin: 0, 0
  path { d: d; stroke: 2 tone round }
}

component Button(label: string, kind: string = "secondary", state: string = "", disabled: bool = false) rect {
  prop down: bool = !disabled && (pressed || state == "pressed")
  prop over: bool = !disabled && (hovered || state == "hover")
  prop main: bool = kind == "primary"
  size: 112, 40; radius: 10
  border: 1 (main || kind == "ghost" ? transparent : (over ? $dim : $line))
  prop plain: color = kind == "ghost" ? (down ? $line : over ? $panel : transparent) : (down ? $line : $panel)
  fill: disabled ? $panel : main ? (down ? darker($accent, 25%) : over ? lighter($accent, 10%) : $accent) : plain
  animate fill: 120ms
  text label {
    w: fill; h: fill; align: center center; font: 14 600
    color: disabled ? $line : main ? #06231a : kind == "ghost" ? $accent : $text
  }
}

component IconButton(d: path, state: string = "") rect {
  prop down: bool = pressed || state == "pressed"
  size: 40, 40; radius: 20; fill: down ? $line : (hovered || state == "hover") ? $panel : transparent
  border: 1 $line
  Icon { at: 10, 10; d: d; size: 20 }
}

component Toggle(on: bool, label: string = "") row {
  prop kx: float = on ? 22 : 2
  animate kx: spring(snappy)
  gap: 10; align: start center
  rect {
    size: 44, 24; radius: 12; fill: on ? $accent : $line
    animate fill: 150ms
    rect { at: kx, 2; size: 20, 20; radius: 10; fill: on ? #06231a : $dim }
  }
  text label { font: 14 }
}

component Checkbox(checked: bool, label: string, state: string = "") row {
  gap: 10; align: start center
  rect {
    size: 20, 20; radius: 5; fill: checked ? $accent : transparent
    border: 2 (checked ? $accent : state == "focus" ? $text : $dim)
    if checked { Icon { at: 2, 2; d: svg("M5 12 L10 17 L19 7"); tone: #06231a; size: 16 } }
  }
  text label { font: 14 }
}

component Radio(selected: bool, label: string) row {
  gap: 10; align: start center
  rect {
    size: 20, 20; radius: 10; fill: transparent; border: 2 (selected ? $accent : $dim)
    if selected { rect { at: 5, 5; size: 10, 10; radius: 5; fill: $accent } }
  }
  text label { font: 14 }
}

component Slider(value: float, label: string, state: string = "") group {
  size: 300, 44
  text label { at: 0, 0; color: $dim; font: 12 500 }
  text "{round(value * 100)} %" { at: 250, 0; w: 50; align: end; font: 12 600 }
  rect { at: 0, 28; size: 300, 4; radius: 2; fill: $line }
  rect { at: 0, 28; size: 300 * value, 4; radius: 2; fill: $accent }
  if state == "drag" { rect { at: 300 * value - 14, 16; size: 28, 28; radius: 14; fill: alpha($accent, 0.25) } }
  rect { at: 300 * value - 8, 22; size: 16, 16; radius: 8; fill: $text }
}

component TextField(value: string, placeholder: string, label: string, state: string = "", error: string = "") group {
  size: 300, 74
  prop tone: color = error != "" ? $danger : state == "focus" ? $accent : $line
  text label { at: 0, 0; color: $dim; font: 12 500 }
  rect {
    at: 0, 18; size: 300, 38; radius: 8; fill: $panel; border: (state == "focus" ? 2 : 1) tone
    text (value == "" ? placeholder : value) { at: 12, 0; h: fill; align: start center; font: 14; color: value == "" ? $dim : $text }
    if state == "focus" { rect { at: 13 + len(value) * 7.6, 10; size: 2, 18; fill: $accent } }
  }
  if error != "" { text error { at: 0, 60; color: $danger; font: 12 } }
}

component ProgressBar(value: float, label: string, busy: bool = false) group {
  size: 300, 32
  text label { at: 0, 0; color: $dim; font: 12 500 }
  rect { at: 0, 22; size: 300, 6; radius: 3; fill: $line }
  group {
    at: 0, 22; size: 300, 6; clip: true
    if busy { rect { at: 90, 0; size: 110, 6; radius: 3; fill: linear(90deg, alpha($accent, 0), $accent, alpha($accent, 0)) } }
    if !busy { rect { size: 300 * value, 6; radius: 3; fill: $accent } }
  }
}

component Gauge(value: float, caption: string, unit: string) group {
  size: 160, 160
  prop shown: float = value
  animate shown: 800ms ease-in-out
  prop end: angle = 135deg + shown * 270deg
  prop tone: color = shown > 0.85 ? $danger : shown > 0.7 ? $warn : $accent
  path { d: arc(80, 80, 64, 135deg, 405deg); stroke: 12 $line round }
  path { d: arc(80, 80, 64, 135deg, end); stroke: 12 tone round }
  text "{round(shown * 100)}" { at: 0, 56; w: fill; align: center; font: 32 700 }
  text unit { at: 0, 96; w: fill; align: center; color: $dim; font: 12 500 }
  text caption { at: 0, 140; w: fill; align: center; color: $dim; font: 12 }
}

component Sparkline(values: list<float>, label: string, value: string) rect {
  size: 300, 120; radius: 12; fill: $panel; border: 1 $line
  text label { at: 14, 12; color: $dim; font: 12 500 }
  text value { at: 14, 28; font: 22 600 }
  group {
    at: 14, 64; size: 272, 44
    path { d: plot_area(values, 272, 44); fill: linear(180deg, alpha($accent, 0.35), alpha($accent, 0)) }
    path { d: plot(values, 272, 44); stroke: 2 $accent round }
  }
}

component ListRow(title: string, sub: string, selected: bool = false, badge: string = "") rect {
  size: 320, 52; radius: 8; fill: selected ? #0f2a24 : (hovered ? $panel : transparent)
  rect { at: 12, 12; size: 28, 28; radius: 14; fill: $line }
  text title { at: 52, 9; font: 14 600 }
  text sub { at: 52, 28; color: $dim; font: 12 }
  if badge != "" { Badge { at: 270, 16; text: badge } }
}

component Badge(text: string, tone: color = $accent) rect {
  size: 38, 20; radius: 10; fill: alpha(tone, 0.18)
  text text { w: fill; h: fill; align: center center; color: tone; font: 11 700 }
}

// v0 has no list indexing: the selected tab is passed by name and by index
component Tabs(labels: list<string>, selected: string, current: int) group {
  size: 360, 40
  rect { at: 0, 39; size: 360, 1; fill: $line }
  row {
    repeat label in labels {
      text label { size: 120, 38; align: center center; font: 14 600; color: label == selected ? $text : $dim }
    }
  }
  prop x: float = current * 120 + 30
  animate x: spring(snappy)
  rect { at: x, 37; size: 60, 3; radius: 2; fill: $accent }
}

component Card(title: string, body: string) rect {
  size: 300, 150; radius: 14; fill: $panel; border: 1 $line
  shadow: 0 8 24 #00000066
  column {
    padding: 16; gap: 8
    text title { font: 16 600 }
    text body { w: 268; color: $dim; font: 13; wrap: true; lines: 3 }
  }
  row { at: 16, 102; gap: 8; Button { label: "Open"; kind: "primary" }; Button { label: "Later"; kind: "ghost" } }
}

component Toast(message: string, tone: color = $accent) rect {
  size: 300, 52; radius: 12; fill: $panel; border: 1 $line; shadow: 0 6 18 #00000080
  rect { at: 0, 0; size: 4, 52; radius: 2; fill: tone }
  Icon { at: 16, 14; d: svg("M5 12 L10 17 L19 7"); tone: tone }
  text message { at: 50, 0; h: fill; align: start center; font: 14 600 }
}

component Tooltip(tip: string) group {
  size: 160, 40
  rect { at: 0, 0; size: 160, 30; radius: 6; fill: $text }
  path { d: svg("M72 30 L80 38 L88 30 Z"); fill: $text }
  text tip { at: 0, 0; size: 160, 30; align: center center; color: $bg; font: 12 600 }
}

component Dropdown(value: string, options: list<string>, open: bool) group {
  size: 220, 180
  rect {
    at: 0, 0; size: 220, 40; radius: 8; fill: $panel; border: 1 (open ? $accent : $line)
    text value { at: 12, 0; h: fill; align: start center; font: 14 }
    Icon { at: 188, 10; d: svg(open ? "M6 15 L12 9 L18 15" : "M6 9 L12 15 L18 9"); tone: $dim; size: 20 }
  }
  if open {
    rect {
      at: 0, 46; size: 220, 4 + len(options) * 34; radius: 8; fill: $panel; border: 1 $line; shadow: 0 8 20 #00000080
      enter: fade 120ms, slide 0 -6 120ms
      column {
        padding: 4; gap: 4
        repeat opt in options {
          rect {
            size: 212, 30; radius: 6; fill: opt == value ? $line : transparent
            text opt { at: 10, 0; h: fill; align: start center; font: 14 }
          }
        }
      }
    }
  }
}

screen Buttons { size: 420, 240; fill: $bg
  column { padding: 24; gap: 16
    row { gap: 12; Button { label: "Start"; kind: "primary" }; Button { label: "Hover"; kind: "primary"; state: "hover" }; Button { label: "Pressed"; kind: "primary"; state: "pressed" } }
    row { gap: 12; Button { label: "Recipe" }; Button { label: "Hover"; state: "hover" }; Button { label: "Pressed"; state: "pressed" } }
    row { gap: 12; Button { label: "Details"; kind: "ghost" }; Button { label: "Ghost hover"; kind: "ghost"; state: "hover" }; Button { label: "Disabled"; disabled: true } }
  }
}
screen IconButtons { size: 400, 240; fill: $bg
  row { padding: 24; gap: 16
    IconButton { d: svg("M12 5 L12 19 M5 12 L19 12") }
    IconButton { d: svg("M6 6 L18 18 M18 6 L6 18"); state: "hover" }
    IconButton { d: svg("M6 9 L12 15 L18 9"); state: "pressed" }
    IconButton { d: svg("M8 5 L19 12 L8 19 Z") }
  }
}
screen Toggles { size: 400, 240; fill: $bg
  column { padding: 24; gap: 18; Toggle { on: true; label: "Coolant pump" }; Toggle { on: false; label: "Night mode" } }
}
screen Checkboxes { size: 400, 240; fill: $bg
  column { padding: 24; gap: 14
    Checkbox { checked: true; label: "Log alarms" }; Checkbox { checked: false; label: "Send report" }
    Checkbox { checked: false; label: "Focused"; state: "focus" }
  }
}
screen Radios { size: 400, 240; fill: $bg
  column { padding: 24; gap: 14; Radio { selected: true; label: "Metric" }; Radio { selected: false; label: "Imperial" } }
}
screen Sliders { size: 400, 240; fill: $bg
  column { padding: 24; gap: 22; Slider { value: 0.62; label: "Feed rate" }; Slider { value: 0.3; label: "Dragging"; state: "drag" } }
}
screen TextFields { size: 400, 290; fill: $bg
  column { padding: 24; gap: 4
    TextField { value: ""; placeholder: "Batch number"; label: "Batch" }
    TextField { value: "A-1024"; placeholder: ""; label: "Focused"; state: "focus" }
    TextField { value: "12x"; placeholder: ""; label: "Quantity"; error: "Numbers only" }
  }
}
screen Progress { size: 400, 240; fill: $bg
  column { padding: 24; gap: 18; ProgressBar { value: 0.72; label: "Batch 72 %" }; ProgressBar { value: 0; label: "Connecting"; busy: true } }
}
screen Gauges { size: 400, 240; fill: $bg
  row { padding: 24; gap: 24; Gauge { value: 0.42; caption: "Spindle"; unit: "%" }; Gauge { value: 0.9; caption: "Load"; unit: "%" } }
}
screen Charts { size: 400, 240; fill: $bg
  Sparkline { at: 24, 24; label: "Temperature"; value: "68.4 °C"
    values: [0.4, 0.45, 0.42, 0.5, 0.58, 0.55, 0.62, 0.6, 0.7, 0.66, 0.72, 0.68, 0.75, 0.7, 0.64, 0.6] }
}
screen Lists { size: 400, 240; fill: $bg
  column { padding: 24; gap: 2
    ListRow { title: "Line 1"; sub: "Running · 284 parts"; badge: "OK" }
    ListRow { title: "Line 2"; sub: "Stopped · door open"; selected: true; badge: "!" }
    ListRow { title: "Line 3"; sub: "Running · 112 parts" }
  }
}
screen TabsScreen { size: 400, 240; fill: $bg
  Tabs { at: 20, 24; labels: ["Overview", "Alarms", "Recipes"]; selected: "Alarms"; current: 1 }
  text "Alarms tab content" { at: 20, 90; color: $dim; font: 14 }
}
screen Dialogs { size: 400, 240; fill: $bg
  text "Screen behind" { at: 20, 20; color: $dim }
  rect { size: 400, 240; fill: #000000a0 }
  rect { at: 50, 40; size: 300, 160; radius: 14; fill: $panel; border: 1 $line; shadow: 0 12 32 #000000aa
    text "Stop the line?" { at: 20, 18; font: 17 600 }
    text "Parts in progress are kept." { at: 20, 48; color: $dim; font: 13 }
    row { at: 20, 104; gap: 12; Button { label: "Cancel" }; Button { label: "Stop"; kind: "primary" } }
  }
}
screen Toasts { size: 400, 240; fill: $bg
  column { padding: 24; gap: 14; Toast { message: "Recipe saved" }; Toast { message: "Door open"; tone: $warn } }
}
screen Cards { size: 400, 240; fill: $bg
  Card { at: 24, 24; title: "Maintenance due"; body: "Spindle A reaches 500 hours in 3 days. Plan the service window now." }
}
screen Badges { size: 400, 240; fill: $bg
  row { padding: 24; gap: 12; Badge { text: "OK" }; Badge { text: "3"; tone: $warn }; Badge { text: "!"; tone: $danger }; Badge { text: "NEW"; tone: $text } }
}
screen Tooltips { size: 400, 240; fill: $bg
  Tooltip { at: 120, 40; tip: "Emergency stop" }
  IconButton { at: 180, 84; d: svg("M6 6 L18 18 M18 6 L6 18"); state: "hover" }
}
screen Dropdowns { size: 504, 240; fill: $bg
  Dropdown { at: 24, 24; value: "Recipe B"; options: ["Recipe A", "Recipe B", "Recipe C"]; open: false }
  Dropdown { at: 260, 24; value: "Recipe B"; options: ["Recipe A", "Recipe B", "Recipe C"]; open: true }
}
screen ScrollViews { size: 400, 240; fill: $bg
  rect { at: 24, 24; size: 340, 190; radius: 10; fill: $panel; border: 1 $line }
  group { at: 24, 24; size: 340, 190; clip: true
    repeat i in 6 { ListRow { at: 6, 6 + i * 54 - 30; title: "Alarm {i + 12}"; sub: "Line {i % 3 + 1} · acknowledged" } }
    rect { at: 330, 8; size: 4, 174; radius: 2; fill: $line }
    rect { at: 330, 30; size: 4, 90; radius: 2; fill: $dim }
  }
}
screen PageStacks { size: 400, 240; fill: $bg
  // a push caught half way: both pages are clipped by the screen on purpose
  group { size: 400, 240; clip: true
    rect { at: -120, 0; size: 400, 240; fill: $panel
      text "Lines" { at: 20, 16; font: 17 600; color: $dim }
    }
    rect { at: 160, 0; size: 400, 240; fill: $bg; shadow: -8 0 24 #00000099
      IconButton { at: 12, 8; d: svg("M15 6 L9 12 L15 18") }
      text "Line 2" { at: 64, 16; font: 17 600 }
    }
  }
}
