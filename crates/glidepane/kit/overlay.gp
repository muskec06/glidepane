// Glidepane kit v0: overlays (phase-2/03b): drawn above the screen with
// `layer: overlay`, outside the clips of their parents. Tooltip is in input.gp.
use "input.gp"

// A modal question: the scrim takes the pointer; `on confirm`, `on cancel`.
component Dialog(open: bool, title: string, text: string = "", confirm: string = "OK", cancel: string = "Cancel") group {
  event confirm
  event cancel
  size: 0, 0
  if open {
    rect {
      layer: overlay; input: true
      at: -parent.x, -parent.y; size: root.w, root.h; fill: alpha($shadow, 0.55)
      enter: fade $base
      leave: fade $fast
    }
    rect {
      layer: overlay; input: true
      at: (root.w - 400) / 2 - parent.x, (root.h - 200) / 2 - parent.y; size: 400, 200
      radius: $radius_lg; fill: $panel; border: 1 $line; shadow: 0 16 40 alpha($shadow, 0.534)
      enter: fade $base, scale 0.96 $base
      leave: fade $fast
      text title { at: 24, 22; font: $text_lg 600 }
      text text { at: 24, 56; w: 352; color: $dim; font: $text_md; wrap: true; lines: 3 }
      Button { at: 152, 140; label: cancel; kind: "ghost"; on click: emit cancel }
      Button { at: 272, 140; label: confirm; kind: "primary"; on click: emit confirm }
    }
  }
}

// A message at the bottom of the screen while `shown`; `on dismiss` from its
// close button (timing out is the app's: clear the message after a while).
component Toast(message: string, shown: bool, tone: color = $accent) group {
  event dismiss
  size: 0, 0
  if shown {
    rect {
      layer: overlay; input: true
      at: (root.w - 360) / 2 - parent.x, root.h - 72 - parent.y; size: 360, 48
      radius: $radius; fill: $panel; border: 1 $line; shadow: 0 8 24 alpha($shadow, 0.401)
      enter: fade 250ms, slide 0 16 250ms
      leave: fade 200ms
      rect { at: 0, 8; size: 4, 32; radius: 2; fill: tone }
      text message { at: 16, 0; size: 280, 48; align: start center; font: $text_md }
      IconButton { at: 312, 4; d: svg("M6 6 L18 18 M18 6 L6 18") ; on click: emit dismiss }
    }
  }
}

// `on change: x = event.value` with the chosen option. Click opens the menu,
// a click elsewhere or Escape closes it; arrows change the value when focused.
component Dropdown(options: list<string>, value: string, placeholder: string = "Choose", width: float = 220) group {
  event change
  prop open: bool = false
  prop idx: int = find(options, value)
  size: width, 40; focusable: true
  on click: open = !open
  on outside: open = false
  on key: {
    open = event.key == "Escape" ? false : open
    emit change(idx < 0 && event.key != "ArrowDown" ? value : options[clamp(idx + (event.key == "ArrowDown" ? 1 : event.key == "ArrowUp" ? -1 : 0), 0, len(options) - 1)])
  }
  rect {
    size: width, 40; radius: $radius_sm; fill: $panel
    border: (focused ? 2 : 1) (focused || open ? $accent : hovered ? $dim : $line)
    text (value == "" ? placeholder : value) { at: 12, 0; size: width - 48, 40; align: start center; font: $text_md; color: value == "" ? $dim : $text }
    Icon { at: width - 32, 10; d: svg("M6 9 L12 15 L18 9"); size: 20; tone: $dim }
  }
  if open {
    rect {
      layer: overlay; input: true
      at: 0, 44; size: width, len(options) * 36 + 8; radius: $radius_sm; fill: $panel; border: 1 $line; shadow: 0 8 24 alpha($shadow, 0.401)
      enter: fade $fast, slide 0 -6 $fast
      leave: fade 80ms
      repeat o, i in options {
        rect {
          at: 4, 4 + i * 36; size: width - 8, 36; radius: 6
          fill: o == value ? alpha($accent, 0.16) : hovered ? $press : transparent
          on click: {
            emit change(o)
            open = false
          }
          text o { at: 10, 0; size: width - 28, 36; align: start center; font: $text_md }
        }
      }
    }
  }
}
