// Buttons and icons of the kit (phase-4/01j): icon + label, danger, large
// (gloves, kiosks), HoldButton for actions that must not happen by accident,
// Segmented choices and TileButtons. Icons: icon("name"), docs/guide/kit.md.
use "@kit"
screen Buttons {
  size: 800, 480; fill: $bg
  out stops: int = 0
  out mode: int = 1
  column {
    at: 24, 24; gap: 16
    row {
      gap: 12
      Button { label: "Start"; kind: "primary"; icon: "play" }
      Button { label: "Settings"; icon: "settings" }
      Button { label: "Delete"; kind: "danger"; icon: "trash-2" }
      Button { icon: "power"; size: 40, 40 }
      Button { label: "Plain" }
    }
    row {
      gap: 12
      Button { label: "Start"; kind: "primary"; icon: "play"; large: true }
      HoldButton { label: "Stop"; icon: "circle-stop"; large: true; on confirm: stops = stops + 1 }
      HoldButton { label: "Open door"; icon: "door-open" }
    }
    Segmented { items: ["Auto", "Heat", "Cool", "Off"]; icons: ["refresh-cw", "flame", "snowflake", "power"]; selected: mode; on select: mode = event.value }
    Segmented { items: ["S", "M", "L"]; selected: 2; large: true }
    row {
      gap: 12
      TileButton { label: "Living room"; icon: "lightbulb"; value: "80%"; on: true }
      TileButton { label: "Blinds"; icon: "blinds"; value: "Open" }
      TileButton { label: "Heating"; icon: "heater"; value: "21.5 °C" }
    }
  }
}
