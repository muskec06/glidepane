// Example app: an in-flat intercom and home panel (phase-4/01o), 1024 x 600.
// The app side, with a simulated door camera, door station, lights and
// blinds, is crates/glidepane/examples/apps/intercom.rs:
//   cargo run -p glidepane --example apps -- intercom
// The door camera is an app image: the app decodes each frame of a recorded
// clip and hands it over with Ui::set_image("door", ...). A visitor walks up
// and rings 5 s after start.
use "@kit"

screen Intercom {
  size: 1024, 600; fill: $bg

  in clock: string = "18:42"
  // "idle", "ringing" or "talking"
  in call: string = "idle"
  in call_time: string = "0:00"
  in door_open: bool = false
  in visitor: bool = false
  // per room: light on (0/1), brightness (0..1), blinds open (0..1)
  in rooms: list<list<float>> = []
  in lights_on: int = 0
  in log: list<list<string>> = []
  in missed: int = 0
  out page: int = 1
  out muted: bool = false
  out room: int = 0
  out scene: int = -1
  out edit: float = 0
  event answer
  event decline
  event hangup
  event open_door
  event light
  event dim
  event blinds
  event set_scene
  event seen

  prop r: list<float> = room < len(rooms) ? rooms[room] : [0, 0, 0]

  // the rail
  rect {
    at: 0, 0; size: 96, 600; fill: $panel
    rect { at: 95, 0; size: 1, 600; fill: $line }
    repeat it, i in ["Door", "Home", "Log"] {
      rect {
        at: 8, 16 + i * 92; size: 80, 80; radius: $radius_lg; focusable: true
        fill: page == i ? alpha($accent, 0.16) : pressed ? $press : transparent
        border: focused ? 2 : 0 $accent
        on click: { page = i; emit seen }
        Icon { at: 26, 14; name: i == 0 ? "video" : i == 1 ? "house" : "history"; size: 28; tone: page == i ? $accent : $dim }
        text it { at: 0, 50; w: 80; align: center; font: $text_sm 600; color: page == i ? $text : $dim }
        if i == 2 && missed > 0 {
          rect {
            at: 52, 6; size: 22, 22; radius: 11; fill: $danger
            text "{missed}" { w: fill; h: fill; align: center center; font: $text_sm 700; color: $on_accent }
          }
        }
      }
    }
    text clock { at: 0, 560; w: 96; align: center; font: $text_md 600; color: $dim }
  }

  if page == 0 {
    group {
      enter: fade $fast
      // the door camera
      rect {
        at: 112, 16; size: 640, 360; fill: #000000
        image "@door" { size: 640, 360; fit: cover }
        rect {
          at: 12, 12; size: 136, 28; radius: 14; fill: alpha(#000000, 0.55)
          rect { at: 12, 10; size: 8, 8; radius: 4; fill: #ff5d5d }
          text "Front door" { at: 28, 0; size: 100, 28; align: start center; font: $text_sm 600; color: #ffffff }
        }
      }
      // the call
      rect {
        at: 112, 392; size: 640, 192; radius: $radius_lg; fill: call == "ringing" ? alpha($warn, 0.14) : $panel
        border: 1 (call == "ringing" ? $warn : $line)
        Icon { at: 24, 26; name: call == "ringing" ? "bell" : call == "talking" ? (muted ? "mic-off" : "mic") : door_open ? "door-open" : "door-closed"; size: 32; tone: call == "ringing" ? $warn : $accent }
        text call == "ringing" ? "Someone is at the door" : call == "talking" ? "Talking to the door" : door_open ? "Door open" : "No call" { at: 72, 26; font: $text_xl 600 }
        text call == "ringing" ? "Answer to talk, or open the door." : call == "talking" ? (muted ? "Muted · {call_time}" : "Microphone on · {call_time}") : door_open ? "The door locks again in a few seconds." : visitor ? "Someone is in front of the door." : "The camera shows the front door." { at: 72, 76; w: 540; font: $text_md; color: $dim }
        StatusLamp { at: 24, 140; state: door_open ? "warn" : "ok"; label: door_open ? "Unlocked" : "Locked"; blink: door_open }
      }
      // what can be done
      column {
        at: 768, 16; w: 240; gap: 12
        if call == "ringing" {
          Button { size: 240, 72; label: "Answer"; icon: "phone"; kind: "primary"; large: true; on click: emit answer }
          Button { size: 240, 72; label: "Decline"; icon: "phone-off"; kind: "danger"; large: true; on click: emit decline }
        }
        if call == "talking" {
          Button { size: 240, 72; label: muted ? "Unmute" : "Mute"; icon: muted ? "mic" : "mic-off"; large: true; on click: muted = !muted }
          Button { size: 240, 72; label: "Hang up"; icon: "phone-off"; kind: "danger"; large: true; on click: emit hangup }
        }
      }
      HoldButton { at: 768, 512; size: 240, 72; label: door_open ? "Door open" : "Open door"; icon: "lock-open"; hint: "Hold to open"; time: 1000ms; large: true; disabled: door_open; on confirm: emit open_door }
    }
  }

  if page == 1 {
    group {
      enter: fade $fast
      text "Scenes" { at: 112, 16; font: $text_lg 600 }
      row {
        at: 112, 48; gap: 16
        repeat s, i in ["Morning", "Away", "Movie", "Night"] {
          TileButton { label: s; icon: i == 0 ? "sun" : i == 1 ? "lock" : i == 2 ? "tv" : "moon"; on: scene == i; on click: { scene = i; emit set_scene } }
        }
      }
      text "{lights_on} lights on" { at: 808, 16; w: 200; align: end; font: $text_md; color: $dim }
      text "Rooms" { at: 112, 184; font: $text_lg 600 }
      Segmented { at: 112, 216; items: ["Living", "Kitchen", "Bedroom", "Hall"]; icons: ["sofa", "lightbulb", "bed", "door-closed"]; selected: room; large: true; on select: room = event.value }
      rect {
        at: 112, 292; size: 896, 292; radius: $radius_lg; fill: $panel; border: 1 $line
        Icon { at: 24, 28; name: r[0] > 0.5 ? "lightbulb" : "lightbulb-off"; size: 28; tone: r[0] > 0.5 ? $warn : $dim }
        Toggle { at: 72, 30; on: r[0] > 0.5; label: "Light"; on change: { edit = event.value ? 1 : 0; emit light } }
        Slider { at: 72, 84; size: 400, 44; label: "Brightness"; value: r[1]; disabled: r[0] < 0.5; on change: { edit = event.value; emit dim } }
        Icon { at: 24, 172; name: "blinds"; size: 28; tone: $dim }
        Slider { at: 72, 168; size: 400, 44; label: "Blinds open"; value: r[2]; on change: { edit = event.value; emit blinds } }
        row {
          at: 536, 166; gap: 12
          Button { label: "Close"; on click: { edit = 0; emit blinds } }
          Button { label: "Open"; on click: { edit = 1; emit blinds } }
        }
      }
    }
  }

  if page == 2 {
    group {
      enter: fade $fast
      text "Door log" { at: 112, 16; font: $text_lg 600 }
      Table { at: 112, 56; size: 896, 528; columns: ["Time", "Event", "Detail"]; widths: [120, 240, 512]; rows: log }
    }
  }
}
