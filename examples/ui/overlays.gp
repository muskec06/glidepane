// The overlay components of kit/overlay.gp together (phase-2/03b).
use "@kit/theme.gp"
use "@kit/overlay.gp"

screen Overlays {
  size: 800, 480; fill: $bg
  out recipe: string = ""
  out ask: bool = false
  out stopped: bool = false
  in msg: string = ""
  event dismissed

  // the menu leaves this clipped box
  group {
    at: 20, 20; size: 240, 44; clip: true
    Dropdown { options: ["Recipe A", "Recipe B", "Recipe C"]; value: recipe; on change: recipe = event.value }
  }
  IconButton { at: 300, 80; d: svg("M6 6 L18 18 M18 6 L6 18"); tip: "Emergency stop" }
  Button { at: 20, 400; label: "Stop line"; kind: "primary"; on click: ask = true }
  text (stopped ? "Line stopped" : "Line running") { at: 160, 400; h: 40; align: start center; color: $dim }
  Dialog {
    open: ask; title: "Stop the line?"; text: "Running batches finish first; new ones wait."; confirm: "Stop"
    on confirm: {
      ask = false
      stopped = true
    }
    on cancel: ask = false
  }
  Toast {
    message: msg; shown: msg != ""; tone: $warn
    on dismiss: emit dismissed
  }
}
