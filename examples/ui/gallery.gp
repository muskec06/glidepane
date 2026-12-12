// The kit in one screen, to compare themes (phase-2/04). The app switches
// themes with Ui::set_theme; `Theme` emits `next_theme` for it.
use "@kit/theme.gp"
use "@kit/input.gp"
use "@kit/display.gp"
use "@kit/overlay.gp"

screen Gallery {
  size: 800, 560; fill: $bg
  out tab: int = 0
  out pump: bool = true
  out log: bool = false
  out unit: int = 0
  out feed: float = 0.6
  out name: string = "Ada"
  out mode: string = "Auto"
  out line: int = 1
  in note: bool = true
  event next_theme

  Tabs { at: 20, 16; labels: ["Controls", "Status", "Log"]; current: tab; on change: tab = event.value }
  Button { at: 20, 76; label: "Start"; kind: "primary" }
  Button { at: 144, 76; label: "Theme"; on click: emit next_theme }
  Button { at: 268, 76; label: "Skip"; kind: "ghost" }
  IconButton { at: 392, 76; d: svg("M6 6 L18 18 M18 6 L6 18") }
  Toggle { at: 20, 136; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Checkbox { at: 20, 176; checked: log; label: "Log alarms"; on change: log = event.value }
  Radio { at: 200, 136; selected: unit == 0; label: "Metric"; on select: unit = 0 }
  Radio { at: 200, 176; selected: unit == 1; label: "Imperial"; on select: unit = 1 }
  Slider { at: 20, 214; value: feed; label: "Feed rate"; on change: feed = event.value }
  TextField { at: 20, 270; value: name; label: "Operator"; on change: name = event.value }
  Dropdown { at: 20, 358; options: ["Auto", "Manual", "Off"]; value: mode; on change: mode = event.value }
  ProgressBar { at: 20, 414; value: 0.45; label: "Batch" }
  Badge { at: 260, 364; text: "3"; tone: $warn }
  Badge { at: 306, 364; text: "OK" }
  Badge { at: 352, 364; text: "!"; tone: $danger }
  Gauge { at: 460, 16; value: 0.62; caption: "Load" }
  Card { at: 460, 186; size: 320, 120; title: "Maintenance due"; body: "Spindle bearings reach their service interval in 3 days." }
  group {
    at: 460, 316; size: 320, 170
    List { items: ["Line 1", "Line 2", "Line 3"]; selected: line; sub: "running"; on select: line = event.value }
  }
  Toast { message: "Recipe saved"; shown: note }
}
