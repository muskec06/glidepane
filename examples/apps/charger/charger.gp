// Example app: an EV charging station (phase-4/01m), 480 x 800 portrait.
// The app side, with a simulated cable, car and power module, is
// crates/glidepane/examples/apps/charger.rs:
//   cargo run -p glidepane --example apps -- charger
// The app sets `state`: idle (no cable), plugged, charging, done, fault.
// The screen picks the charge limit and sends start, stop and retry.
// The tariff is an example, not an operator's price.
use "@kit"

screen Charger {
  size: 480, 800; fill: $bg

  in state: string = "idle"
  in clock: string = "14:00"
  in soc: float = 0
  in power: float = 0
  in energy: float = 0
  in elapsed: string = "0:00"
  in cost: string = "0.00"
  in eta: string = ""
  in tariff: string = "0.39"
  in max_power: float = 50
  in ended: string = ""
  in fault_title: string = ""
  in fault_text: string = ""
  out limit: int = 0
  event start
  event stop
  event retry

  prop target: float = limit == 0 ? 80 : limit == 1 ? 90 : 100
  prop ring: float = clamp(soc / 100, 0, 1)
  animate ring: $slow ease-out

  // header
  rect {
    at: 0, 0; size: 480, 64; fill: $panel
    rect { at: 0, 63; size: 480, 1; fill: $line }
    Icon { at: 20, 18; name: "zap"; size: 28; tone: $accent }
    text "Bay 2" { at: 58, 12; font: $text_lg 700 }
    text "CCS2 · up to {max_power:.0} kW" { at: 58, 38; font: $text_sm; color: $dim }
    text clock { at: 380, 20; w: 80; align: end; font: $text_md 600; color: $dim }
  }

  // cable and car
  row {
    at: 20, 80; gap: 24
    StatusLamp { state: state == "idle" ? "off" : state == "fault" ? "alarm" : "ok"; label: state == "idle" ? "No cable" : "Cable locked" }
    StatusLamp {
      state: state == "charging" ? "ok" : state == "fault" ? "alarm" : state == "idle" ? "off" : "warn"
      blink: state == "charging"
      label: state == "idle" ? "No car" : state == "charging" ? "Charging" : state == "fault" ? "Fault" : "Car ready"
    }
  }

  if state == "idle" {
    column {
      at: 0, 120; size: 480, 600; align: center center; gap: 16
      enter: fade $base
      rect {
        size: 160, 160; radius: 80; fill: alpha($accent, 0.12)
        Icon { at: 44, 44; name: "plug"; size: 72; tone: $accent }
      }
      text "Plug in to charge" { font: $text_xl 600 }
      text "Take the cable from the holder and" { font: $text_md; color: $dim }
      text "plug it into your car." { font: $text_md; color: $dim }
    }
  }

  if state == "plugged" {
    group {
      enter: fade $base
      column {
        at: 0, 140; w: 480; align: center start; gap: 12
        Icon { name: "car"; size: 72; tone: $accent }
        text "Car connected" { font: $text_xl 600 }
        text "Battery {soc:.0} %" { font: $text_md; color: $dim }
      }
      text "Charge to" { at: 60, 360; font: $text_sm 500; color: $dim }
      Segmented { at: 60, 382; items: ["80 %", "90 %", "100 %"]; selected: limit; large: true; on select: limit = event.value }
      text limit == 2 ? "Charging to 100 % is slow at the end." : "Best for the battery on daily trips." { at: 60, 456; w: 360; font: $text_sm; color: $dim }
    }
  }

  if state == "charging" || state == "done" || state == "fault" {
    group {
      at: 140, 120; size: 200, 200
      path { d: arc(100, 100, 88, 0deg, 360deg); stroke: 16 $line }
      path { d: arc(100, 100, 88, -90deg, -90deg + ring * 360deg); stroke: 16 (state == "fault" ? $danger : $accent) round }
      text "{soc:.0} %" { at: 0, 72; w: 200; align: center; font: $text_xl 700 }
      text state == "charging" ? "to {target:.0} %" : state == "done" ? "charged" : "stopped" { at: 0, 112; w: 200; align: center; font: $text_sm; color: $dim }
    }
    grid {
      at: 20, 340; columns: 2; gap: 12
      rect {
        size: 214, 84; radius: $radius_lg; fill: $panel; border: 1 $line
        text "Power" { at: 16, 12; font: $text_sm; color: $dim }
        text "{power:.1} kW" { at: 16, 38; font: $text_xl 700 }
      }
      rect {
        size: 214, 84; radius: $radius_lg; fill: $panel; border: 1 $line
        text "Energy" { at: 16, 12; font: $text_sm; color: $dim }
        text "{energy:.2} kWh" { at: 16, 38; font: $text_xl 700 }
      }
      rect {
        size: 214, 84; radius: $radius_lg; fill: $panel; border: 1 $line
        text "Time" { at: 16, 12; font: $text_sm; color: $dim }
        text elapsed { at: 16, 38; font: $text_xl 700 }
      }
      rect {
        size: 214, 84; radius: $radius_lg; fill: $panel; border: 1 $line
        text "Cost" { at: 16, 12; font: $text_sm; color: $dim }
        text "€{cost}" { at: 16, 38; font: $text_xl 700 }
      }
    }
  }

  if state == "charging" {
    group {
      enter: fade $base
      row {
        at: 20, 540; gap: 8; align: start center
        Icon { name: "clock"; size: 20; tone: $dim }
        text eta { font: $text_md; color: $dim }
      }
      HoldButton { at: 20, 704; size: 440, 72; label: "Stop charging"; icon: "square"; hint: "Hold to stop"; large: true; on confirm: emit stop }
    }
  }

  if state == "done" {
    group {
      enter: fade $base
      row {
        at: 20, 540; gap: 10; align: start center
        Icon { name: "circle-check"; size: 28; tone: $accent }
        text ended { font: $text_lg 600 }
      }
      text "Unplug the cable and put it back in the holder." { at: 20, 584; w: 440; font: $text_md; color: $dim }
    }
  }

  if state == "fault" {
    group {
      enter: fade $base
      rect {
        at: 20, 540; size: 440, 140; radius: $radius_lg; fill: alpha($danger, 0.12); border: 1 $danger
        Icon { at: 20, 20; name: "triangle-alert"; size: 28; tone: $danger }
        text fault_title { at: 60, 22; font: $text_lg 600 }
        text fault_text { at: 20, 64; w: 400; font: $text_md; color: $dim; wrap: true; lines: 3 }
      }
      Button { at: 20, 704; size: 440, 72; label: "Try again"; icon: "rotate-ccw"; large: true; on click: emit retry }
    }
  }

  if state == "plugged" {
    Button { at: 20, 704; size: 440, 72; label: "Start charging"; icon: "zap"; kind: "primary"; large: true; on click: emit start }
  }

  // the tariff, always shown
  text state == "plugged" || state == "idle" ? "Example tariff €{tariff} per kWh · no idle fee" : "" { at: 20, 660; w: 440; align: center; font: $text_sm; color: $dim }
}
