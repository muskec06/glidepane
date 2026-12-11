// The first screen of docs/guide/getting-started.md.
use "@kit"

screen Hello {
  size: 360, 200; fill: $bg
  out count: int = 0

  text "Hello, Glidepane" { at: 24, 24; font: $text_xl 600; color: $text }
  text "Pressed {count} times" { at: 24, 70; font: $text_md; color: $dim }
  Button { at: 24, 120; label: "Press"; kind: "primary"; on click: count = count + 1 }
}
