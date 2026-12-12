// The input components of kit/input.gp working together (phase-2/02a).
use "@kit/theme.gp"
use "@kit/input.gp"

screen Controls {
  size: 400, 300; fill: $bg
  out clicks: int = 0
  out pump: bool = false
  out log: bool = true
  out unit: int = 0
  out feed: float = 0.5
  event start
  event close

  Button { at: 20, 20; label: "Start"; kind: "primary"; on click: { clicks = clicks + 1; emit start } }
  Button { at: 144, 20; label: "Disabled"; disabled: true; on click: clicks = clicks + 100 }
  IconButton { at: 268, 20; d: svg("M6 6 L18 18 M18 6 L6 18"); on click: emit close }
  Toggle { at: 20, 80; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Checkbox { at: 20, 120; checked: log; label: "Log alarms"; on change: log = event.value }
  Radio { at: 20, 160; selected: unit == 0; label: "Metric"; on select: unit = 0 }
  Radio { at: 160, 160; selected: unit == 1; label: "Imperial"; on select: unit = 1 }
  Slider { at: 20, 210; value: feed; label: "Feed rate"; on change: feed = event.value }
}

// TextField (phase-2/02c): load with screen "Fields".
screen Fields {
  size: 400, 280; fill: $bg
  out name: string = ""
  out sent: string = ""
  out batch: string = "B-1042"
  TextField {
    at: 20, 20; value: name; label: "Operator"; placeholder: "Your name"
    on change: name = event.value
    on submit: sent = event.value
  }
  TextField { at: 20, 110; value: batch; label: "Batch"; error: batch == "" ? "Required" : ""; on change: batch = event.value }
  TextField { at: 20, 200; value: "Line 3"; label: "Station"; disabled: true }
}
