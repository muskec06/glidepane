// The second screen of docs/guide/getting-started.md: values in and out,
// conditions and lists.
use "@kit"

screen Status {
  size: 420, 300; fill: $bg
  in temp: float = 21.5
  in alarms: list<string> = ["Door open", "Filter due"]
  out pump: bool = true
  out feed: float = 0.6

  text "Line 1" { at: 24, 20; font: $text_lg 600; color: $text }
  text "{temp:.1} °C" { at: 300, 24; font: $text_md; color: temp > 30 ? $danger : $dim }
  Toggle { at: 24, 64; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Slider { at: 24, 104; value: feed; label: "Feed rate"; on change: feed = event.value }
  if !pump {
    text "Pump is off" { at: 24, 164; font: $text_sm 600; color: $warn; enter: fade 150ms }
  }
  column {
    at: 24, 196; gap: 6
    repeat a, i in alarms {
      row {
        gap: 8; align: start center; enter: fade 200ms, delay i * 40ms
        rect { size: 8, 8; radius: 4; fill: $warn }
        text "{i + 1}. {a}" { font: $text_sm; color: $text }
      }
    }
  }
}
