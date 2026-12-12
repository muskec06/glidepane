// A showcase screen for the promo videos: an EV charger, kit components only.
use "@kit"

screen Charger {
  size: 800, 480; fill: $bg
  in charge: float = 0.42
  in power: list<float> = [0.2, 0.35, 0.5, 0.62, 0.7, 0.74, 0.76, 0.75, 0.77, 0.78]
  in kw: string = "74.6"
  in added: string = "18.3"
  in minutes: int = 23
  in done: bool = false
  out tab: int = 0
  event stop

  text "Bay 3" { at: 24, 22; font: $text_xl 700; color: $text }
  Badge { at: 132, 32; w: 84; h: 24; text: done ? "Done" : "Charging"; tone: done ? $accent : $warn }
  Tabs { at: 440, 20; labels: ["Session", "Tariff", "Help"]; current: tab; width: 110; on change: tab = event.value }

  rect {
    at: 24, 90; size: 360, 300; radius: $radius_lg; fill: $panel; border: 1 $line
    Gauge { at: 100, 24; value: charge; caption: "Battery"; warn: 1.1; danger: 1.1 }
    text "{minutes} min to 80 %" { at: 24, 214; font: $text_lg 600; color: $text }
    ProgressBar { at: 24, 250; value: charge / 0.8; label: "Target 80 %"; w: 312 }
  }
  Sparkline { at: 404, 90; values: power; label: "Power"; value: "{kw} kW" }
  rect {
    at: 404, 204; size: 372, 186; radius: $radius_lg; fill: $panel; border: 1 $line
    text "Energy added" { at: 20, 18; font: $text_sm; color: $dim }
    text "{added} kWh" { at: 20, 40; font: $text_xl 700; color: $text }
    text "Cost so far" { at: 200, 18; font: $text_sm; color: $dim }
    text "€ 6.41" { at: 200, 40; font: $text_xl 700; color: $text }
    text "Connector CCS2 · 150 kW max" { at: 20, 110; font: $text_md; color: $dim }
    text "Card ending 4821" { at: 20, 136; font: $text_md; color: $dim }
  }
  Button { at: 24, 412; label: "Stop charging"; w: 360; on click: emit stop }
  Button { at: 404, 412; label: "Receipt"; kind: "ghost"; w: 372 }
  Toast { at: 470, 300; message: "Charging complete"; shown: done }
}
