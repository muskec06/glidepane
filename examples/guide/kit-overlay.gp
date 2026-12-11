// Overlays of the kit (docs/guide/kit.md): drawn above the screen.
use "@kit"

screen KitOverlay {
  size: 480, 320; fill: $bg
  out mode: string = "Auto"
  out ask: bool = true
  in saved: bool = true
  event stop

  Dropdown { at: 20, 20; options: ["Auto", "Manual", "Off"]; value: mode; on change: mode = event.value }
  Button { at: 260, 20; label: "Stop"; on click: ask = true }
  Dialog {
    open: ask; title: "Stop the line?"; text: "Running batches finish first."; confirm: "Stop"
    on confirm: {
      ask = false
      emit stop
    }
    on cancel: ask = false
  }
  Toast { message: "Recipe saved"; shown: saved }
}
