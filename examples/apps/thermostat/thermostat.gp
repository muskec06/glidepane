// Example app: a thermostat and home panel (phase-4/01n). `size: fill`: it
// takes the display's size (made for 800 x 480 and 1280 x 800). The app side,
// with a simulated room, weather and week clock, is
// crates/glidepane/examples/apps/thermostat.rs:
//   cargo run -p glidepane --example apps -- thermostat [--display 1280x800]
// The screen owns the target, the mode and what is being edited; the app owns
// the room, the schedule (it applies a period's temperature when it starts)
// and a manual hold, which lasts until the next period.
use "@kit"

screen Thermostat {
  size: fill; fill: $bg

  in room: float = 20.5
  in humidity: float = 45
  in outdoor: float = 8
  // "heating", "cooling" or "idle"
  in action: string = "idle"
  in clock: string = "08:00"
  in today: string = "Monday"
  in next: string = ""
  in held: bool = false
  // a row per day (Monday first): start minute and °C of Wake, Leave, Return, Sleep
  in schedule: list<list<float>> = []
  out target: float = 21
  out mode: int = 0
  out page: int = 0
  out day: int = 0
  out period: int = 0
  out edit_time: int = 0
  out edit_temp: float = 21
  event adjust
  event resume
  event set_time
  event set_temp
  event copy_all

  prop names: list<string> = ["Wake", "Leave", "Return", "Sleep"]
  prop days: list<string> = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
  prop row: list<float> = day < len(schedule) ? schedule[day] : [0, 0, 0, 0, 0, 0, 0, 0]
  prop off: bool = mode == 3
  prop f: float = clamp((target - 10) / 20, 0, 1)
  animate f: $base ease-out
  prop tone: color = off ? $dim : action == "heating" ? $warn : action == "cooling" ? $accent : $text

  column {
    size: fill, fill; padding: $pad; gap: $gap

    // header
    row {
      size: fill, 48; align: start center; gap: 12
      Icon { name: "thermometer"; size: 28; tone: $accent }
      text "Living room" { font: $text_lg 700; grow: 1 }
      text "{today} {clock}" { font: $text_md 600; color: $dim }
      Segmented { items: ["Home", "Schedule"]; icons: ["house", "calendar"]; selected: page; on select: page = event.value }
    }

    if page == 0 {
      row {
        grow: 1; gap: $gap

        // the dial
        rect {
          grow: 1; fill: $panel; radius: $radius_lg; border: 1 $line
          column {
            size: fill, fill; align: center center; gap: 16
            row {
              align: center center; gap: 20
              Button { size: 72, 72; icon: "minus"; large: true; disabled: off; on click: { target = clamp(target - 0.5, 10, 30); emit adjust } }
              group {
                size: 220, 220; focusable: !off; input: !off
                on key: {
                  target = clamp(target + (event.key == "ArrowUp" || event.key == "ArrowRight" ? 0.5 : event.key == "ArrowDown" || event.key == "ArrowLeft" ? -0.5 : 0), 10, 30)
                  emit adjust
                }
                path { d: arc(110, 110, 98, 135deg, 405deg); stroke: 14 $line round }
                path { d: arc(110, 110, 98, 135deg, 135deg + f * 270deg); stroke: 14 (off ? $dim : $accent) round }
                if focused { rect { at: 0, 0; size: 220, 220; radius: 110; border: 2 $text; input: false } }
                text off ? "Off" : "Target" { at: 0, 56; w: 220; align: center; font: $text_sm 500; color: $dim }
                text off ? "—" : "{target:.1}°" { at: 0, 78; w: 220; align: center; font: 56 600 }
                text off ? "" : action == "heating" ? "Heating" : action == "cooling" ? "Cooling" : "Holding" { at: 0, 150; w: 220; align: center; font: $text_sm 600; color: tone }
              }
              Button { size: 72, 72; icon: "plus"; large: true; disabled: off; on click: { target = clamp(target + 0.5, 10, 30); emit adjust } }
            }
            Segmented { items: ["Heat", "Cool", "Auto", "Off"]; icons: ["flame", "snowflake", "refresh-cw", "power"]; selected: mode; on select: mode = event.value }
          }
        }

        // room, weather and the schedule
        column {
          size: 300, fill; gap: $gap
          rect {
            size: 300, 72; fill: $panel; radius: $radius_lg; border: 1 $line
            Icon { at: 16, 24; name: "thermometer"; tone: $dim }
            text "Room" { at: 52, 26; font: $text_md; color: $dim }
            text "{room:.1} °C" { at: 140, 20; w: 144; align: end; font: $text_lg 600 }
          }
          rect {
            size: 300, 72; fill: $panel; radius: $radius_lg; border: 1 $line
            Icon { at: 16, 24; name: "droplet"; tone: $dim }
            text "Humidity" { at: 52, 26; font: $text_md; color: $dim }
            text "{humidity:.0} %" { at: 140, 20; w: 144; align: end; font: $text_lg 600 }
          }
          rect {
            size: 300, 72; fill: $panel; radius: $radius_lg; border: 1 $line
            Icon { at: 16, 24; name: outdoor < 3 ? "snowflake" : "sun"; tone: $dim }
            text "Outdoor" { at: 52, 26; font: $text_md; color: $dim }
            text "{outdoor:.1} °C" { at: 140, 20; w: 144; align: end; font: $text_lg 600 }
          }
          rect {
            size: 300, fill; grow: 1; fill: $panel; radius: $radius_lg; border: 1 $line
            Icon { at: 16, 16; name: held ? "timer" : "calendar"; tone: held ? $warn : $dim }
            text held ? "Manual hold" : "Schedule" { at: 52, 18; font: $text_md 600 }
            text next { at: 16, 50; w: 268; font: $text_sm; color: $dim; wrap: true; lines: 2 }
            if held {
              Button { at: 16, 88; size: 268, 44; label: "Resume schedule"; icon: "rotate-ccw"; on click: emit resume }
            }
          }
        }
      }
    }

    if page == 1 {
      column {
        grow: 1; gap: $gap
        Segmented { items: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]; selected: day; on select: day = event.value }
        row {
          grow: 1; gap: $gap
          column {
            size: 300, fill; gap: 8
            repeat p, i in ["Wake", "Leave", "Return", "Sleep"] {
              rect {
                size: 300, 62; radius: $radius_lg; focusable: true
                fill: period == i ? alpha($accent, 0.18) : $panel
                border: (focused ? 2 : 1) (focused ? $text : period == i ? $accent : $line)
                on click: period = i
                Icon { at: 16, 19; name: i == 0 ? "sun" : i == 1 ? "door-closed" : i == 2 ? "house" : "moon"; tone: $dim }
                text p { at: 52, 20; font: $text_md 600 }
                text (floor(row[i * 2] / 60) < 10 ? "0" : "") + "{floor(row[i * 2] / 60)}:" + (row[i * 2] % 60 < 10 ? "0" : "") + "{row[i * 2] % 60}" { at: 132, 20; w: 64; font: $text_md 600; color: period == i ? $text : $dim }
                text "{row[i * 2 + 1]:.1} °C" { at: 196, 20; w: 88; align: end; font: $text_md 600 }
              }
            }
          }
          rect {
            grow: 1; fill: $panel; radius: $radius_lg; border: 1 $line
            text "{days[day]} · {names[period]}" { at: 20, 16; font: $text_lg 600 }
            TimePicker { at: 20, 56; label: "Starts at"; value: row[period * 2]; minute_step: 15; on change: { edit_time = event.value; emit set_time } }
            Stepper { at: 236, 74; label: "Temperature"; value: row[period * 2 + 1]; min: 10; max: 30; step: 0.5; decimals: 1; unit: "°C"; on change: { edit_temp = event.value; emit set_temp } }
            Button { at: 20, 216; label: "Copy {days[day]} to every day"; icon: "calendar"; on click: emit copy_all }
          }
        }
      }
    }
  }
}
