// Display and structure components of the kit (docs/guide/kit.md).
use "@kit"

screen KitDisplay {
  size: 720, 420; fill: $bg
  out tab: int = 0
  out line: int = 1
  in temps: list<float> = [20.5, 21, 21.8, 21.2, 22.4, 23.1, 22.8]

  Tabs { at: 20, 16; labels: ["Overview", "Alarms", "Log"]; current: tab; on change: tab = event.value }
  ProgressBar { at: 20, 80; value: 0.45; label: "Batch" }
  ProgressBar { at: 20, 130; value: 0; label: "Waiting"; busy: true }
  Badge { at: 20, 190; text: "3"; tone: $warn }
  Badge { at: 66, 190; text: "OK" }
  Badge { at: 112, 190; text: "!"; tone: $danger }
  Sparkline { at: 20, 236; values: temps; label: "Temperature"; value: "22.8 °C" }
  Gauge { at: 380, 16; value: 0.62; caption: "Load" }
  Ring { at: 570, 24; value: 0.7; size: 130; thickness: 12; start: 135; sweep: 270; label: "21.5"; caption: "°C" }
  Card { at: 380, 186; size: 320, 100; title: "Maintenance due"; body: "Spindle bearings reach their service interval in 3 days." }
  group {
    at: 380, 296; size: 320, 110
    List { items: ["Line 1", "Line 2"]; selected: line; sub: "running"; on select: line = event.value }
  }
}
