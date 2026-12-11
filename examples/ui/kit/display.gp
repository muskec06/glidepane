// Glidepane kit v0: display and structure components (phase-2/03a). Needs a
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
