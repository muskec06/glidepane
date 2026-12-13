// Example app: a feed pump HMI (phase-4/01k). The app side, with a
// simulated pump, is crates/glidepane/examples/apps/pump.rs:
//   cargo run -p glidepane --example apps -- pump            (window)
//   sudo target/release/examples/apps pump --kms              (DRM/KMS)
// The screen owns what it shows and how; the app feeds `in` values, reads
// `out` values and handles the events: start, stop, ack, reset, apply.
use "@kit"

screen Pump {
  size: 800, 480; fill: $bg

  // from the app
  in clock: string = "14:00"
  in state: string = "running"
  in pressure: float = 4.5
  in flow: float = 38.0
  in motor: float = 52.0
  in setpoint: float = 4.5
  in trend: list<float> = []
  in alarms: list<list<string>> = []
  in open_alarms: int = 0
  in banner: string = ""
  in can_start: bool = false
  // to the app
  out mode: int = 0
  out speed: float = 0.6
  out acked: int = -1
  out editing: bool = false
  out entry: string = ""
  in entry_error: string = ""
  event start
  event stop
  event ack
  event ack_banner
  event reset
  event apply

  // top bar
  rect {
    at: 0, 0; size: 800, 52; fill: $panel
    rect { at: 0, 51; size: 800, 1; fill: $line }
    Icon { at: 16, 14; name: "factory"; tone: $accent }
    text "P-101 Feed pump" { at: 50, 14; font: $text_lg 600 }
    StatusLamp {
      at: 236, 16
      state: state == "running" ? "ok" : state == "tripped" ? "alarm" : "off"
      label: state == "running" ? "Running" : state == "tripped" ? "Tripped" : "Stopped"
      blink: state == "tripped"
    }
    if open_alarms > 0 {
      Badge { at: 560, 15; text: "{open_alarms} open"; tone: $danger }
    }
    Icon { at: 680, 15; name: "clock"; size: 20; tone: $dim }
    text clock { at: 708, 15; font: $text_md 600; color: $dim }
  }

  // pressure trend with the setpoint and the high limit
  TrendChart {
    at: 16, 64; size: 500, 180
    series: [trend]; names: ["Discharge pressure"]; unit: "bar"
    min: 0; max: 8; decimals: 1
    x_labels: ["-60 s", "-30 s", "now"]
    limits: [setpoint, 6.2]
  }

  // live values
  row {
    at: 16, 256; gap: 10
    repeat v, i in [["Pressure", "{pressure:.2} bar", "gauge"], ["Flow", "{flow:.1} m³/h", "waves"], ["Motor", "{motor:.0} °C", "thermometer"]] {
      rect {
        size: 160, 64; radius: $radius; fill: $panel; border: 1 (i == 2 && motor > 75 ? $warn : $line)
        Icon { at: 12, 12; name: v[2]; size: 18; tone: $dim }
        text v[0] { at: 38, 12; font: $text_sm 500; color: $dim }
        text v[1] { at: 12, 32; w: 136; font: $text_lg 600; color: i == 2 && motor > 75 ? $warn : $text }
      }
    }
  }

  AlarmList { at: 16, 332; size: 500, 132; items: alarms; on ack: { acked = event.value; emit ack } }

  // controls
  rect {
    at: 532, 64; size: 252, 400; radius: $radius_lg; fill: $panel; border: 1 $line
    text "Mode" { at: 16, 14; font: $text_sm 500; color: $dim }
    Segmented { at: 16, 34; items: ["Auto", "Manual"]; icons: ["refresh-cw", "hand"]; selected: mode; on select: mode = event.value }
    if mode == 0 {
      text "Setpoint" { at: 16, 92; font: $text_sm 500; color: $dim }
      text "{setpoint:.1} bar" { at: 16, 112; font: $text_xl 600 }
      Button { at: 160, 112; size: 76, 40; label: "Edit"; icon: "pencil"; on click: { entry = ""; editing = true } }
    }
    if mode == 1 {
      Slider { at: 16, 96; size: 220, 44; label: "Pump speed"; value: speed; on change: speed = event.value }
    }
    Button { at: 16, 176; size: 220, 64; label: "Start"; icon: "play"; kind: "primary"; large: true; disabled: !can_start; on click: emit start }
    HoldButton { at: 16, 252; size: 220, 64; label: "Stop"; icon: "circle-stop"; hint: "Hold to stop"; large: true; disabled: state != "running"; on confirm: emit stop }
    Button { at: 16, 332; size: 220, 48; label: "Reset trip"; icon: "rotate-ccw"; kind: "ghost"; disabled: state != "tripped" || open_alarms > 0; on click: emit reset }
  }

  AlarmBanner { text: banner; shown: banner != ""; time: clock; on ack: emit ack_banner }

  // setpoint entry
  if editing {
    rect {
      layer: overlay; at: 0, 0; size: 800, 480; fill: alpha($shadow, 0.55); input: true
      enter: fade $base
    }
    rect {
      layer: overlay; at: 220, 30; size: 360, 420; radius: $radius_lg; fill: $panel; border: 1 $line
      shadow: 0 16 40 alpha($shadow, 0.5)
      enter: fade $base, scale 0.96 $base
      text "Discharge setpoint" { at: 24, 20; font: $text_lg 600 }
      text "1.0 to 6.0 bar" { at: 24, 46; font: $text_sm; color: $dim }
      rect {
        at: 24, 72; size: 312, 52; radius: $radius_sm; fill: $bg; border: 1 (entry_error != "" ? $danger : $line)
        text entry == "" ? "{setpoint:.1}" : entry { at: 14, 0; h: 52; align: start center; font: $text_xl 600; color: entry == "" ? $dim : $text }
        text "bar" { at: 270, 0; h: 52; align: start center; font: $text_md; color: $dim }
      }
      text entry_error { at: 24, 128; font: $text_sm 500; color: $danger }
      grid {
        at: 24, 150; columns: 3; gap: 8
        repeat k in ["7", "8", "9", "4", "5", "6", "1", "2", "3", ".", "0", "C"] {
          Button { size: 98, 48; label: k; kind: k == "C" ? "ghost" : "secondary"; on click: entry = k == "C" ? "" : len(entry) < 5 ? entry + k : entry }
        }
      }
      Button { at: 104, 360; label: "Cancel"; kind: "ghost"; on click: editing = false }
      Button { at: 224, 360; label: "Apply"; icon: "check"; kind: "primary"; on click: emit apply }
    }
  }
}
