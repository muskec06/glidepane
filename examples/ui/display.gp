// The display components of kit/display.gp together (phase-2/03a).
use "@kit/theme.gp"
use "@kit/display.gp"

screen Display {
  size: 800, 480; fill: $bg
  in done: float = 0.4
  in busy: bool = false
  in load: float = 0.62
  in temps: list<float> = [0.3, 0.4, 0.35, 0.5, 0.6, 0.55, 0.7, 0.65, 0.8, 0.75]
  in lines: list<string> = ["Line 1", "Line 2", "Line 3"]
  out tab: int = 0
  out line: int = -1

  Tabs { at: 20, 16; labels: ["Overview", "Alarms", "History"]; current: tab; on change: tab = event.value }
  ProgressBar { at: 20, 80; value: done; label: "Batch" }
  ProgressBar { at: 20, 124; value: 0; label: "Syncing"; busy: busy }
  Gauge { at: 340, 70; value: load; caption: "Load" }
  Sparkline { at: 20, 176; values: temps; label: "Temperature"; value: "7.5 °C" }
  Card { at: 20, 316; title: "Maintenance due"; body: "Spindle bearings reach their service interval in 3 days." }
  Badge { at: 530, 24; text: "3"; tone: $warn }
  Badge { at: 576, 24; text: "OK" }
  group {
    at: 520, 70; size: 260, 400
    List { items: lines; selected: line; sub: "running"; on select: line = event.value }
  }
}
