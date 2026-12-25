// Glidepane kit v0: display and structure components. Needs a
// theme with the tokens of theme.gp.
use "input.gp"

// value 0..1 eases in 300 ms; busy: a band sweeps (loop, redraws every frame).
component ProgressBar(value: float, label: string, busy: bool = false) group {
  size: 300, 32
  prop shown: float = clamp(value, 0, 1)
  animate shown: $slow ease-out
  text label { at: 0, 0; color: $dim; font: $text_sm 500 }
  if !busy { text "{round(shown * 100)} %" { at: parent.w - 60, 0; w: 60; align: end; font: $text_sm 600 } }
  rect { at: 0, 22; size: parent.w, 6; radius: 3; fill: $line }
  group {
    at: 0, 22; size: parent.w, 6; clip: true
    if busy { rect { at: loop(1200ms) * (parent.w + 110) - 110, 0; size: 110, 6; radius: 3; fill: linear(90deg, alpha($accent, 0), $accent, alpha($accent, 0)) } }
    if !busy { rect { size: parent.w * shown, 6; radius: 3; fill: $accent } }
  }
}

// value 0..1 moves in 800 ms; the arc turns warn / danger above the thresholds.
component Gauge(value: float, caption: string, unit: string = "%", warn: float = 0.7, danger: float = 0.85) group {
  size: 160, 160
  prop shown: float = clamp(value, 0, 1)
  animate shown: 800ms ease-in-out
  prop tone: color = shown > danger ? $danger : shown > warn ? $warn : $accent
  animate tone: 200ms
  path { d: arc(80, 80, 64, 135deg, 405deg); stroke: 12 $line round }
  path { d: arc(80, 80, 64, 135deg, 135deg + shown * 270deg); stroke: 12 tone round }
  text "{round(shown * 100)}" { at: 0, 56; w: fill; align: center; font: $text_xl 700 }
  text unit { at: 0, 96; w: fill; align: center; color: $dim; font: $text_sm 500 }
  text caption { at: 0, 140; w: fill; align: center; color: $dim; font: $text_sm }
}

// A ring or dial of any size: `value` 0..1 fills `sweep` degrees from
// `start` (0 = 3 o'clock, -90 = 12 o'clock, clockwise). `label` in the middle,
// `caption` under it; children are drawn on top (a custom centre).
component Ring(value: float, size: float = 160, thickness: float = 12, start: float = -90, sweep: float = 360, tone: color = $accent, track: color = $line, label: string = "", caption: string = "") group {
  size: size, size
  prop shown: float = clamp(value, 0, 1)
  animate shown: 600ms ease-out
  animate tone: 200ms
  path { d: arc(size / 2, size / 2, (size - thickness) / 2, start * 1deg, (start + sweep) * 1deg); stroke: thickness track round }
  path { d: arc(size / 2, size / 2, (size - thickness) / 2, start * 1deg, (start + shown * sweep) * 1deg); stroke: thickness tone round; visible: shown > 0.001 }
  text label { at: 0, size / 2 - size * 0.14; w: size; align: center; font: $family (size * 0.18) 700; color: $text }
  text caption { at: 0, size / 2 + size * 0.08; w: size; align: center; font: $text_sm; color: $dim }
}

component Sparkline(values: list<float>, label: string, value: string) rect {
  size: 300, 120; radius: $radius_lg; fill: $panel; border: 1 $line
  text label { at: 14, 12; color: $dim; font: $text_sm 500 }
  text value { at: 14, 28; font: 22 600 }
  group {
    at: 14, 64; size: parent.w - 28, 44
    path { d: plot_area(values, parent.w, 44); fill: linear(180deg, alpha($accent, 0.35), alpha($accent, 0)) }
    path { d: plot(values, parent.w, 44); stroke: 2 $accent round }
  }
}

component Badge(text: string, tone: color = $accent) rect {
  size: 38, 20; radius: 10; fill: alpha(tone, 0.18)
  text text { w: fill; h: fill; align: center center; color: tone; font: 11 700 }
}

// Lifts on hover (shadow 150 ms).
component Card(title: string, body: string) rect {
  input: true
  size: 300, 150; radius: $radius_lg; fill: $panel; border: 1 (hovered ? $dim : $line)
  prop lift: float = hovered ? 1 : 0
  animate lift: $base
  shadow: 0 (4 + 6 * lift) (16 + 12 * lift) alpha($shadow, 0.3 + 0.2 * lift)
  text title { at: $pad, $pad; font: 16 600 }
  text body { at: $pad, 28 + $pad; w: parent.w - 2 * $pad; color: $dim; font: 13; wrap: true; lines: 3 }
}

// `on change: tab = event.value` with the new index (click, or arrows when focused).
component Tabs(labels: list<string>, current: int, width: float = 120) group {
  event change
  size: width * len(labels), 40; focusable: true
  on key: emit change(clamp(current + (event.key == "ArrowRight" ? 1 : event.key == "ArrowLeft" ? -1 : 0), 0, len(labels) - 1))
  rect { at: 0, 39; size: parent.w, 1; fill: $line }
  row {
    repeat label, i in labels {
      rect {
        size: width, 38; fill: transparent
        on click: emit change(i)
        text label { w: fill; h: fill; align: center center; font: $text_md 600; color: i == current ? $text : hovered ? lighter($dim, 20%) : $dim }
      }
    }
  }
  prop x: float = current * width + width / 4
  animate x: spring(snappy)
  rect { at: x, 37; size: width / 2, 3; radius: 2; fill: $accent }
  if focused { rect { at: -4, -4; size: parent.w + 8, 48; radius: $radius_sm; border: 2 $text; input: false } }
}

// One row of a List.
component ListRow(title: string, sub: string, selected: bool = false) rect {
  size: parent.w, 52; radius: $radius_sm; fill: selected ? alpha($accent, 0.12) : (hovered ? $panel : transparent)
  animate fill: $fast
  rect { at: 12, 12; size: 28, 28; radius: 14; fill: selected ? $accent : $line }
  text title { at: 52, 9; font: $text_md 600 }
  text sub { at: 52, 28; color: $dim; font: $text_sm }
}

// items: "title|subtitle" strings; rows fade and slide in, staggered 40 ms;
// `on select: line = event.value` with the index.
component List(items: list<string>, selected: int = -1, sub: string = "") column {
  event select
  size: fill, fill; gap: 4
  repeat item, i in items {
    ListRow {
      title: item; sub: sub; selected: i == selected
      enter: fade 200ms, slide 0 12 200ms, delay i * 40ms
      leave: fade $base
      on click: emit select(i)
    }
  }
}

// The top of a page in a page stack: `on back` from the back button; the
// app shows the previous screen with Transition::Pop.
component PageHeader(title: string, back: bool = true) rect {
  event back
  size: parent.w, 56; fill: $panel
  if back { IconButton { at: 8, 8; d: svg("M15 6 L9 12 L15 18"); tip: "Back"; on click: emit back } }
  text title { at: back ? 56 : 20, 0; h: 56; align: start center; font: 17 600 }
  rect { at: 0, 55; size: parent.w, 1; fill: $line }
}

// A trend: up to four series from the app (`series`, one list of values per
// series, drawn between `min` at the bottom and `max` at the top) over a grid
// with five y labels (`decimals` 0..2), up to seven x labels spread from the
// first to the last value, a legend (`names`) and up to four limit lines.
component TrendChart(series: list<list<float>>, names: list<string> = [], title: string = "", unit: string = "", min: float = 0, max: float = 1, decimals: int = 0, x_labels: list<string> = [], limits: list<float> = []) rect {
  size: 480, 260; radius: $radius_lg; fill: $panel; border: 1 $line
  prop pl: float = 56
  prop pw: float = w - pl - 20
  prop ph: float = h - 44 - 40
  prop xy: float = h - 30
  row {
    at: 16, 12; gap: 8; align: start center
    text title { font: $text_md 600; color: $text }
    text unit { font: $text_sm; color: $dim }
  }
  row {
    at: 16, 12; w: parent.w - 36; gap: 14; align: end center
    repeat s in 4 {
      if s < len(names) {
        row {
          gap: 6; align: start center
          rect { size: 10, 10; radius: 5; fill: s == 0 ? $accent : s == 1 ? $warn : s == 2 ? $danger : $dim }
          text names[s] { font: $text_sm; color: $dim }
        }
      }
    }
  }
  repeat k in 5 {
    rect { at: pl, 44 + k * ph / 4; size: pw, 1; fill: $line }
    text (decimals <= 0 ? "{max - (max - min) * k / 4:.0}" : decimals == 1 ? "{max - (max - min) * k / 4:.1}" : "{max - (max - min) * k / 4:.2}") {
      at: 8, 44 + k * ph / 4 - 8; size: pl - 16, 16; align: end center; font: $text_sm; color: $dim
    }
  }
  group {
    at: pl, 44; size: pw, ph; clip: true
    if len(series) == 1 {
      path { d: plot_area(series[0], parent.w, parent.h, min, max); fill: linear(180deg, alpha($accent, 0.3), alpha($accent, 0)) }
    }
    repeat q in 4 {
      if q < len(limits) {
        rect { at: 0, parent.h - (limits[q] - min) / (max - min) * parent.h - 1; size: parent.w, 2; fill: alpha($danger, 0.8) }
      }
    }
    repeat s in 4 {
      if s < len(series) {
        path { d: plot(series[s], parent.w, parent.h, min, max); stroke: 2 (s == 0 ? $accent : s == 1 ? $warn : s == 2 ? $danger : $dim) round }
      }
    }
  }
  repeat q in 7 {
    if q < len(x_labels) {
      text x_labels[q] {
        at: q == 0 ? pl : q == len(x_labels) - 1 ? pl + pw - 80 : pl + q * pw / (len(x_labels) - 1) - 40, xy
        size: 80, 16; align: (q == 0 ? start : q == len(x_labels) - 1 ? end : center) center; font: $text_sm; color: $dim
      }
    }
  }
}

// Rows from the app under a header: `rows` (each a list of cell texts),
// `columns` the header, `widths` per column (else equal), `aligns` per column
// ("start" or "end"). Up to 100 rows and 8 columns; the rows scroll.
// `on select` gets the row index; `selected` highlights a row (-1: none).
component Table(columns: list<string>, rows: list<list<string>>, widths: list<float> = [], aligns: list<string> = [], selected: int = -1, row_h: float = 36) rect {
  event select
  size: 480, 260; radius: $radius_lg; fill: $panel; border: 1 $line
  prop eq: float = (w - 24) / clamp(len(columns), 1, 8)
  prop x1: float = len(widths) > 0 ? widths[0] : eq
  prop x2: float = x1 + (len(widths) > 1 ? widths[1] : eq)
  prop x3: float = x2 + (len(widths) > 2 ? widths[2] : eq)
  prop x4: float = x3 + (len(widths) > 3 ? widths[3] : eq)
  prop x5: float = x4 + (len(widths) > 4 ? widths[4] : eq)
  prop x6: float = x5 + (len(widths) > 5 ? widths[5] : eq)
  prop x7: float = x6 + (len(widths) > 6 ? widths[6] : eq)
  repeat j in 8 {
    if j < len(columns) {
      text columns[j] {
        at: 12 + (j == 0 ? 0 : j == 1 ? x1 : j == 2 ? x2 : j == 3 ? x3 : j == 4 ? x4 : j == 5 ? x5 : j == 6 ? x6 : x7) + 8, 0
        size: (len(widths) > j ? widths[j] : eq) - 16, 40; align: (aligns[j] == "end" ? end : start) center
        font: $text_sm 600; color: $dim
      }
    }
  }
  rect { at: 0, 40; size: parent.w, 1; fill: $line }
  scroll {
    at: 1, 41; size: parent.w - 2, parent.h - 42
    group {
      size: parent.w, len(rows) * row_h
      repeat i in 100 {
        if i < len(rows) {
          rect {
            at: 0, i * row_h; size: parent.w, row_h
            fill: i == selected ? alpha($accent, 0.16) : pressed ? $press : hovered ? alpha($line, 0.5) : transparent
            on click: emit select(i)
            repeat j in 8 {
              if j < len(columns) {
                text rows[i][j] {
                  at: 11 + (j == 0 ? 0 : j == 1 ? x1 : j == 2 ? x2 : j == 3 ? x3 : j == 4 ? x4 : j == 5 ? x5 : j == 6 ? x6 : x7) + 8, 0
                  size: (len(widths) > j ? widths[j] : eq) - 16, row_h; align: (aligns[j] == "end" ? end : start) center
                  font: $text_md; color: $text
                }
              }
            }
          }
        }
      }
    }
  }
}

// A busy indicator: an arc that turns once every 900 ms.
component Spinner(size: float = 32, tone: color = $accent) group {
  size: size, size; origin: size / 2, size / 2; rotate: loop(900ms) * 360deg
  path { d: arc(size / 2, size / 2, size / 2 - 3, 0deg, 360deg); stroke: 3 alpha(tone, 0.2) }
  path { d: arc(size / 2, size / 2, size / 2 - 3, 0deg, 100deg); stroke: 3 tone round }
}

// A status light: state "off", "ok", "warn" or "alarm"; `blink` pulses it
// (not when off). A label to its right.
component StatusLamp(state: string = "off", label: string = "", blink: bool = false) row {
  gap: 8; align: start center
  prop tone: color = state == "ok" ? $accent : state == "warn" ? $warn : state == "alarm" ? $danger : $line
  prop on: bool = state == "ok" || state == "warn" || state == "alarm"
  group {
    size: 20, 20; opacity: blink && on ? (loop(1000ms) < 0.5 ? 1 : 0.35) : 1
    if on { rect { size: 20, 20; radius: 10; fill: alpha(tone, 0.25) } }
    rect { at: 4, 4; size: 12, 12; radius: 6; fill: tone }
  }
  if label != "" { text label { font: $text_md; color: on ? $text : $dim } }
}

// An alarm across the top of a screen while `shown`: severity "alarm" or
// "warn", the time it came; `on ack` from its Acknowledge button.
component AlarmBanner(text: string, shown: bool, severity: string = "alarm", time: string = "", ack: string = "Acknowledge") group {
  event ack
  size: 0, 0
  prop tone: color = severity == "warn" ? $warn : $danger
  if shown {
    rect {
      layer: overlay; input: true
      at: -parent.x, -parent.y; size: root.w, 52; fill: mix($panel, tone, 0.12); border: 1 tone
      enter: fade $base, slide 0 -20 $base
      leave: fade $fast
      rect { at: 0, 0; size: 4, 52; fill: tone }
      StatusLamp { at: 16, 16; state: severity; blink: true }
      text text { at: 48, 0; size: root.w - 360, 52; align: start center; font: $text_md 600; color: $text }
      text time { at: root.w - 300, 0; size: 120, 52; align: end center; font: $text_sm; color: $dim }
      Button { at: root.w - 164, 6; w: 152; label: ack; kind: "ghost"; on click: emit ack }
    }
  }
}

// Alarms from the app, newest first: `items`, each [severity, time, text,
// state] with severity "alarm", "warn" or "ok" (cleared) and state "" or
// "acked". Up to 50 rows; they scroll. `on ack` gets the row index.
component AlarmList(items: list<list<string>>, ack: string = "Ack") rect {
  event ack
  size: 480, 260; radius: $radius_lg; fill: $panel; border: 1 $line
  scroll {
    at: 1, 1; size: parent.w - 2, parent.h - 2
    group {
      size: parent.w, len(items) * 48
      repeat i in 50 {
        if i < len(items) {
          rect {
            at: 0, i * 48; size: parent.w, 48
            rect { at: 0, 47; size: parent.w, 1; fill: $line }
            StatusLamp { at: 14, 14; state: items[i][0]; blink: items[i][3] != "acked" && items[i][0] != "ok" }
            text items[i][1] { at: 46, 0; size: 64, 48; align: start center; font: $text_sm; color: $dim }
            text items[i][2] {
              at: 116, 0; size: parent.w - 216, 48; align: start center; font: $text_md
              color: items[i][3] == "acked" || items[i][0] == "ok" ? $dim : $text
            }
            if items[i][3] != "acked" && items[i][0] != "ok" {
              Button { at: parent.w - 92, 6; w: 80; h: 36; label: ack; kind: "ghost"; on click: emit ack(i) }
            }
          }
        }
      }
    }
  }
}
