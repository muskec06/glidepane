use "@kit/theme.gp"

component Tile(label: string, value: string, unit: string, tone: color = $text) rect {
  fill: $panel; radius: 14; border: 1 $line
  column {
    padding: 14; gap: 4
    text label { color: $dim; font: 12 500 }
    row {
      gap: 5; align: start end
      text value { color: tone; font: 26 600 }
      text unit { color: $dim; font: 13 }
    }
  }
}

component Button(label: string, primary: bool = false, tone: color = $accent) rect {
  radius: 12; border: 1 (primary ? transparent : $line)
  fill: primary ? (pressed ? darker(tone, 25%) : tone) : (pressed ? $line : $panel)
  animate fill: 120ms
  text label { w: fill; h: fill; align: center center; color: primary ? #06231a : $text; font: 15 600 }
}

component Gauge(value: float, caption: string) rect {
  fill: $panel; radius: 14; border: 1 $line
  prop shown: float = value
  animate shown: 1000ms ease-in-out
  prop end: angle = 135deg + shown * 270deg
  prop tone: color = shown > 0.85 ? $danger : shown > 0.7 ? $warn : $accent
  animate tone: 300ms
  group {
    at: (parent.w - 230) / 2, 22; size: 230, 230
    path { d: arc(115, 115, 95, 135deg, 405deg); stroke: 16 $line round }
    path { d: arc(115, 115, 95, 135deg, end); stroke: 16 tone round }
    path { d: line(polar(115, 115, 52, end), polar(115, 115, 78, end)); stroke: 3 $text round }
    text "{round(shown * 3000)}" { at: 0, 82; w: fill; align: center; font: 44 700 }
    text "RPM" { at: 0, 136; w: fill; align: center; color: $dim; font: 13 500 }
  }
  text caption { at: 0, parent.h - 34; w: fill; align: center; color: $dim; font: 13 }
}

screen Dashboard {
  size: 800, 480; fill: $bg
  in rpm: float = 0.42
  in samples: list<float>
  in temperature: string = "68.4"
  in pressure: string = "4.2"
  in output: string = "1 284"
  in clock: string = "14:32"
  in running: bool = true
  event toggle, recipe, alarms, stop

  // status bar
  row {
    size: fill, 48; padding: 0 20; gap: 10; align: start center
    text "Line 3 · Spindle A" { font: 16 600 }
    group { grow: 1 }
    rect {
      size: 96, 26; radius: 13; fill: running ? #12352b : #3a2a12
      row {
        padding: 0 10; gap: 7; align: start center
        rect { size: 8, 8; radius: 4; fill: running ? $accent : $warn }
        text running ? "Running" : "Paused" { color: running ? $accent : $warn; font: 12 600 }
      }
    }
    text clock { color: $dim; font: 14 }
  }
  rect { at: 0, 47; size: fill, 1; fill: $line }

  Gauge { at: 20, 64; size: 290, 316; value: rpm; caption: "Spindle speed · limit 3000" }

  Tile { at: 326, 64; size: 146, 84; label: "Temperature"; value: temperature; unit: "°C" }
  Tile { at: 484, 64; size: 146, 84; label: "Pressure"; value: pressure; unit: "bar" }
  Tile { at: 642, 64; size: 138, 84; label: "Output"; value: output; unit: "pcs"; tone: $accent }

  // vibration chart
  rect {
    at: 326, 160; size: 454, 220; fill: $panel; radius: 14; border: 1 $line
    text "Vibration, last 60 s" { at: 16, 12; color: $dim; font: 12 500 }
    text "mm/s" { at: 16, 12; w: parent.w - 32; align: end; color: $dim; font: 12 }
    repeat i in 3 { rect { at: 16, 62 + i * 48; size: parent.w - 32, 1; fill: $line } }
    group {
      at: 16, 40; size: 422, 164
      path { d: plot_area(samples, w, h); fill: linear(180deg, #2fd6a355, #2fd6a300) }
      path { d: plot(samples, w, h); stroke: 2 $accent round }
    }
  }

  row {
    at: 20, 396; size: 760, 64; gap: 12
    Button { grow: 1; label: running ? "Pause" : "Start"; primary: true; on click: emit toggle }
    Button { grow: 1; label: "Recipe"; on click: emit recipe }
    Button { grow: 1; label: "Alarms"; on click: emit alarms }
    Button { grow: 1; label: "Stop"; primary: true; tone: $danger; on click: emit stop }
  }
}
