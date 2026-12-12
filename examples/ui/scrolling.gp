// scroll and the page stack (phase-2/03c).
use "@kit/theme.gp"
use "@kit/display.gp"

screen Lines {
  size: 800, 480; fill: $bg
  in lines: list<string> = ["Line 1", "Line 2", "Line 3", "Line 4", "Line 5", "Line 6", "Line 7", "Line 8", "Line 9", "Line 10", "Line 11", "Line 12", "Line 13", "Line 14", "Line 15", "Line 16", "Line 17", "Line 18", "Line 19", "Line 20"]
  out picked: int = -1
  out off: float = 0
  out feed: float = 0.5
  event open

  PageHeader { title: "Lines"; back: false }
  scroll {
    at: 20, 76; size: 340, 380
    on change: off = event.value
    column {
      w: 320; gap: 4
      repeat item, i in lines {
        ListRow {
          title: item; sub: "running"; selected: i == picked
          on click: {
            picked = i
            emit open
          }
        }
      }
      Slider { value: feed; label: "Feed rate (scrolled)"; on change: feed = event.value }
    }
  }
  scroll {
    at: 400, 76; size: 380, 120; axis: horizontal
    row {
      gap: 12
      repeat i in 8 { Card { title: "Card {i + 1}"; body: "Swipe sideways." } }
    }
  }
}

screen Line {
  size: 800, 480; fill: $bg
  event back
  PageHeader { title: "Line details"; on back: emit back }
  text "Throughput, alarms and recipe of the line." { at: 20, 80; color: $dim }
}
