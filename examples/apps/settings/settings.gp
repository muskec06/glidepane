// Example app: device settings, 800 x 480: Wi-Fi with a password on the
// on-screen keyboard, and power (brightness, screen timeout, restart).
// The app side, with simulated networks, is
// crates/glidepane/examples/apps/settings.rs:
//   cargo run -p glidepane --example apps -- settings
// A network is [name, secured "1" or "0", strength "0".."3"]. The demo
// password of every secured network is "glidepane".
use "@kit"

screen Settings {
  size: 800, 480; fill: $bg

  in networks: list<list<string>> = []
  in connected: string = ""
  in connecting: bool = false
  in join_error: string = ""
  in power_state: string = ""
  out section: int = 0
  out wifi: bool = true
  out joining: int = -1
  out pass: string = ""
  out brightness: float = 0.8
  out timeout: int = 1
  event pick
  event connect
  event power

  prop ask: string = ""

  SideNav { at: 0, 0; size: 200, 480; items: ["Wi-Fi", "Power"]; icons: ["wifi", "power"]; current: section; on select: section = event.value }

  if section == 0 {
    group {
      enter: fade $fast
      text "Wi-Fi" { at: 224, 22; font: $text_xl 700 }
      Toggle { at: 700, 26; on: wifi; on change: wifi = event.value }
      text !wifi ? "Wi-Fi is off" : connecting ? "Connecting…" : connected != "" ? "Connected to {connected}" : "Not connected" {
        at: 224, 62; w: 540; font: $text_sm; color: connected != "" && wifi ? $accent : $dim
      }
      if wifi {
        column {
          at: 216, 92; w: 568; gap: 6
          // six rows fit; a list of the app would count as many more elements
          // towards the limit (docs/ui-language-v0.md, untrusted input)
          repeat i in 6 {
            if i < len(networks) {
              rect {
                size: 568, 52; radius: $radius_sm; fill: pressed ? $press : $panel; border: 1 (networks[i][0] == connected ? $accent : $line)
                input: true; focusable: true
                on click: emit pick(i)
                Icon { at: 16, 15; name: "wifi"; size: 22; tone: networks[i][2] == "0" ? $dim : $text }
                text networks[i][0] { at: 52, 17; w: 300; font: $text_md 500 }
                if networks[i][0] == connected {
                  text "Connected" { at: 360, 18; w: 120; align: end; font: $text_sm 600; color: $accent }
                }
                if networks[i][1] == "1" {
                  Icon { at: 520, 15; name: "lock"; size: 20; tone: $dim }
                }
                row {
                  at: 492, 18; gap: 3; align: start end
                  repeat b in 3 {
                    rect { size: 4, 6 + b * 5; radius: 1; fill: b < (networks[i][2] == "3" ? 3 : networks[i][2] == "2" ? 2 : networks[i][2] == "1" ? 1 : 0) ? $text : $line }
                  }
                }
              }
            }
          }
        }
      }
    }
  }

  if section == 1 {
    group {
      enter: fade $fast
      text "Power" { at: 224, 22; font: $text_xl 700 }
      Slider { at: 224, 80; w: 400; value: brightness; label: "Brightness {brightness * 100:.0} %"; on change: brightness = event.value }
      text "Turn the screen off after" { at: 224, 160; font: $text_sm 500; color: $dim }
      Segmented { at: 224, 182; items: ["1 min", "5 min", "Never"]; selected: timeout; on select: timeout = event.value }
      row {
        at: 224, 270; gap: 12
        Button { label: "Restart"; icon: "rotate-ccw"; on click: ask = "restart" }
        Button { label: "Power off"; icon: "power"; kind: "danger"; on click: ask = "off" }
      }
      text power_state { at: 224, 330; w: 540; font: $text_md 600; color: $warn }
    }
  }

  // joining a secured network: the password on the on-screen keyboard
  if joining >= 0 && joining < len(networks) {
    rect {
      at: 0, 0; size: 800, 480; fill: $bg; input: true
      enter: fade $fast
      text "Join {networks[joining][0]}" { at: 24, 20; font: $text_lg 700 }
      TextField {
        at: 24, 60; w: 420; value: pass; label: "Password"; secret: true; error: join_error
        disabled: connecting
        on change: pass = event.value
        on submit: emit connect
      }
      row {
        at: 460, 78; gap: 10
        Button { label: "Cancel"; on click: { joining = -1; pass = "" } }
        Button { label: connecting ? "Connecting…" : "Connect"; kind: "primary"; disabled: connecting || len(pass) < 8; on click: emit connect }
      }
      Keyboard { at: 0, 262; w: 800 }
    }
  }

  Dialog {
    open: ask != ""
    title: ask == "off" ? "Power off?" : "Restart?"
    text: ask == "off" ? "The screen goes dark until the power button is pressed." : "The device is back in about a minute."
    confirm: ask == "off" ? "Power off" : "Restart"
    on confirm: { emit power(ask); ask = "" }
    on cancel: ask = ""
  }
}
