// hello.gp after one edit (promo: hot reload).
use "@kit"

screen Hello {
  size: 360, 200; fill: $bg
  out count: int = 0

  text "Hello, Line 3" { at: 24, 24; font: $text_xl 600; color: $text }
  text "Pressed {count} times" { at: 24, 70; font: $text_md; color: $dim }
  Button { at: 24, 120; label: "Start"; kind: "primary"; on click: count = count + 1 }
}
