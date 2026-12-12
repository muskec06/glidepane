use "@kit"

screen Pump {
  size: 480, 300; fill: $bg
  out running: bool = false
  out speed: float = 0.6

  text "Coolant pump" { at: 24, 20; font: $text_xl 600; color: $text }
  text "Speed {speed * 100:.0} %" { at: 24, 72; font: $text_md; color: $dim }
  Toggle { at: 24, 110; on: running; label: "Running"; on change: running = event.value }
  Slider { at: 24, 160; value: speed; label: "Speed"; w: 300; on change: speed = event.value }
  text "Saves the settings and restarts the pump" { at: 24, 236; size: 300, 40; wrap: true; font: $text_md; color: $dim }
}
