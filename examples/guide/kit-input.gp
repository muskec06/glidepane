// Input components of the kit (docs/guide/kit.md).
use "@kit"

screen KitInput {
  size: 440, 330; fill: $bg
  out pump: bool = true
  out log: bool = false
  out unit: int = 0
  out feed: float = 0.6
  out name: string = "Ada"
  event start

  Button { at: 20, 20; label: "Start"; kind: "primary"; on click: emit start }
  Button { at: 144, 20; label: "Pause" }
  Button { at: 268, 20; label: "Skip"; kind: "ghost" }
  IconButton { at: 380, 20; d: svg("M6 6 L18 18 M18 6 L6 18"); tip: "Close" }
  Toggle { at: 20, 80; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Checkbox { at: 20, 120; checked: log; label: "Log alarms"; on change: log = event.value }
  Radio { at: 220, 80; selected: unit == 0; label: "Metric"; on select: unit = 0 }
  Radio { at: 220, 120; selected: unit == 1; label: "Imperial"; on select: unit = 1 }
  Slider { at: 20, 160; value: feed; label: "Feed rate"; on change: feed = event.value }
  TextField { at: 20, 220; value: name; label: "Operator"; placeholder: "Name"; on change: name = event.value }
}
