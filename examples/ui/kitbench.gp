// One screen with the kit components for the frame-time bench (phase-2/03c);
// crates/glidepane/examples/kit_bench.rs changes its inputs on a script.
use "@kit/theme.gp"
use "@kit/display.gp"
use "@kit/overlay.gp"

screen KitBench {
  size: 800, 480; fill: $bg
  in done: float = 0.3
  in busy: bool = true
  in load: float = 0.5
  in temps: list<float> = [0.3, 0.4, 0.35, 0.5, 0.6, 0.55, 0.7, 0.65, 0.8, 0.75]
  in lines: list<string> = ["Line 1", "Line 2", "Line 3"]
  in tab: int = 0
  in ask: bool = false
  in msg: string = ""
  in pump: bool = false
  in feed: float = 0.5
  in name: string = "Ada"
  out recipe: string = "Recipe A"

  Tabs { at: 20, 12; labels: ["Overview", "Alarms", "History"]; current: tab; width: 100 }
  Badge { at: 340, 22; text: "3"; tone: $warn }
  Dropdown { at: 560, 12; options: ["Recipe A", "Recipe B", "Recipe C"]; value: recipe; on change: recipe = event.value }
  ProgressBar { at: 20, 70; value: done; label: "Batch"; w: 240 }
  ProgressBar { at: 20, 112; value: 0; label: "Syncing"; busy: busy; w: 240 }
  Gauge { at: 280, 60; value: load; caption: "Load" }
  Sparkline { at: 460, 70; values: temps; label: "Temperature"; value: "7.5 °C" }
  Toggle { at: 20, 160; on: pump; label: "Coolant pump" }
  Slider { at: 20, 200; value: feed; label: "Feed rate"; w: 240 }
  TextField { at: 460, 200; value: name; label: "Operator" }
  IconButton { at: 300, 240; d: svg("M6 6 L18 18 M18 6 L6 18"); tip: "Emergency stop" }
  scroll {
    at: 20, 260; size: 260, 200
    column {
      w: 240; gap: 4
      repeat item, i in lines { ListRow { title: item; sub: "running"; selected: i == 1 } }
    }
  }
  Card { at: 460, 290; title: "Maintenance due"; body: "Spindle bearings reach their service interval in 3 days." }
  Dialog { open: ask; title: "Stop the line?"; text: "Running batches finish first."; confirm: "Stop" }
  Toast { message: msg; shown: msg != "" }
}
