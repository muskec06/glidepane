// A screen that takes the size of the display (`size: fill`): rows and
// columns with `grow` share whatever room there is (docs/ui-language-v0.md §1).
use "@kit"

screen Fill {
  size: fill; fill: $bg
  in temp: float = 21.5
  out pump: bool = true

  column {
    size: fill, fill; gap: $gap; padding: $pad
    row {
      size: fill, 40; align: start center; gap: $gap
      text "Line 1" { font: $text_lg 600; color: $text; grow: 1 }
      StatusLamp { state: pump ? "ok" : "off"; label: pump ? "Running" : "Stopped" }
    }
    row {
      grow: 1; gap: $gap
      rect {
        grow: 1; fill: $panel; radius: $radius
        text "{temp:.1} °C" { at: 16, 16; font: $text_xl 600; color: $text }
      }
      rect {
        size: 260, fill; fill: $panel; radius: $radius
        Toggle { at: 16, 16; on: pump; label: "Coolant pump"; on change: pump = event.value }
      }
    }
  }
}
