// Example app: a coffee kiosk (phase-4/01l), 1024 x 600. The app side, with
// a simulated machine (stock, water tank, brewing), is
// crates/glidepane/examples/apps/kiosk.rs:
//   cargo run -p glidepane --example apps -- kiosk
// Pages: menu -> detail -> brewing -> done (back to the menu after 8 s), or
// error. The screen moves between menu and detail itself; the app starts
// brewing (`brew`), ends it, and goes back to the menu after 30 s untouched.
use "@kit"

screen Kiosk {
  size: 1024, 600; fill: $bg

  // from the app: [name, image, price, in stock ("1"/"0"), description]
  in products: list<list<string>> = []
  in prices: list<float> = []
  in clock: string = "08:00"
  in water: float = 1.8
  in progress: float = 0
  in step: string = ""
  in countdown: int = 8
  in error_title: string = ""
  in error_text: string = ""
  // shared with the app
  out page: string = "menu"
  out product: int = 0
  out size: int = 1
  out sugar: float = 0
  out cups: float = 1
  event brew
  event cancel

  prop factor: float = size == 0 ? 0.85 : size == 2 ? 1.25 : 1
  prop total: float = (product < len(prices) ? prices[product] : 0) * factor * cups
  prop name: string = product < len(products) ? products[product][0] : ""

  // header
  rect {
    at: 0, 0; size: 1024, 64; fill: $panel
    rect { at: 0, 63; size: 1024, 1; fill: $line }
    Icon { at: 24, 18; name: "coffee"; size: 28; tone: $accent }
    text "Corner Café" { at: 64, 18; font: $text_lg 700 }
    row {
      at: 760, 20; gap: 8; align: start center
      Icon { name: "droplet"; size: 18; tone: water < 0.4 ? $warn : $dim }
      text "Water {water:.1} L" { font: $text_sm 600; color: water < 0.4 ? $warn : $dim }
    }
    text clock { at: 924, 20; w: 76; align: end; font: $text_md 600; color: $dim }
  }

  if page == "menu" {
    group {
      enter: fade $base
      text "Choose a drink" { at: 32, 82; font: $text_xl 600 }
      grid {
        at: 32, 136; columns: 3; gap: 16
        repeat p, i in products {
          rect {
            size: 309, 212; radius: $radius_lg; fill: $panel; border: (focused ? 2 : 1) (focused ? $text : $line)
            input: p[3] == "1"; focusable: p[3] == "1"
            on click: { product = i; size = 1; sugar = 0; cups = 1; page = "detail" }
            image p[1] { at: 1, 1; size: 307, 132; fit: cover }
            text p[0] { at: 16, 146; font: $text_lg 600; color: p[3] == "1" ? $text : $dim }
            text "€{p[2]}" { at: 200, 146; w: 93; align: end; font: $text_lg 600; color: p[3] == "1" ? $accent : $dim }
            text p[4] { at: 16, 178; w: 277; font: $text_sm; color: $dim }
            if p[3] != "1" {
              rect { at: 1, 1; size: 307, 132; fill: alpha($bg, 0.6); input: false }
              rect {
                at: 16, 16; size: 92, 28; radius: 14; fill: $danger
                text "Sold out" { w: fill; h: fill; align: center center; font: $text_sm 700; color: $on_accent }
              }
            }
          }
        }
      }
    }
  }

  if page == "detail" {
    group {
      enter: fade $base
      image product < len(products) ? products[product][1] : "" { at: 32, 88; size: 440, 300; fit: cover }
      text name { at: 32, 404; font: $text_xl 600 }
      text product < len(products) ? products[product][4] : "" { at: 32, 452; w: 440; font: $text_md; color: $dim; wrap: true; lines: 2 }
      Button { at: 32, 512; label: "Back"; icon: "arrow-left"; kind: "ghost"; large: true; on click: page = "menu" }
      rect {
        at: 504, 88; size: 488, 488; radius: $radius_lg; fill: $panel; border: 1 $line
        text "Size" { at: 24, 20; font: $text_sm 500; color: $dim }
        Segmented { at: 24, 42; items: ["Small", "Medium", "Large"]; selected: size; large: true; on select: size = event.value }
        Stepper { at: 24, 128; label: "Sugar"; value: sugar; min: 0; max: 3; unit: "spoons"; on change: sugar = event.value }
        Stepper { at: 248, 128; label: "Cups"; value: cups; min: 1; max: 2; on change: cups = event.value }
        rect { at: 24, 216; size: 440, 1; fill: $line }
        text "Total" { at: 24, 236; font: $text_md; color: $dim }
        text "€{total:.2}" { at: 24, 260; font: $text_xl 700 }
        text "Pay at the counter or with the card reader below." { at: 24, 310; w: 440; font: $text_sm; color: $dim }
        Button { at: 24, 400; size: 440, 64; label: cups > 1 ? "Brew 2 cups" : "Brew"; icon: "coffee"; kind: "primary"; large: true; on click: emit brew }
      }
    }
  }

  if page == "brewing" {
    column {
      at: 0, 64; size: 1024, 536; align: center center; gap: 20
      enter: fade $base
      Spinner { size: 72 }
      text "Brewing your {name}" { font: $text_xl 600 }
      text step { font: $text_md; color: $dim }
      ProgressBar { size: 480, 32; value: progress; label: "" }
      HoldButton { label: "Cancel"; icon: "x"; hint: "Hold to cancel"; time: 1000ms; on confirm: emit cancel }
    }
  }

  if page == "done" {
    column {
      at: 0, 64; size: 1024, 536; align: center center; gap: 16
      enter: fade $base, scale 0.96 $base
      Icon { name: "circle-check"; size: 96; tone: $accent }
      text "Enjoy your {name}" { font: $text_xl 600 }
      text "Please take your cup." { font: $text_md; color: $dim }
      Button { label: "New order"; icon: "rotate-ccw"; large: true; on click: page = "menu" }
      text "Back to the menu in {countdown} s" { font: $text_sm; color: $dim }
    }
  }

  if page == "error" {
    column {
      at: 0, 64; size: 1024, 536; align: center center; gap: 16
      enter: fade $base
      Icon { name: "triangle-alert"; size: 96; tone: $danger }
      text error_title { font: $text_xl 600 }
      text error_text { font: $text_md; color: $dim }
      Button { label: "Back to the menu"; icon: "arrow-left"; large: true; size: 240, 64; on click: page = "menu" }
    }
  }
}
