// A screen with two lints (docs/guide/tools.md): run `glidepane lint` on it.
use "@kit"

screen Crowded {
  size: 240, 120; fill: $bg
  text "A long label that does not fit" { at: 10, 10; size: 120, 20; font: $text_md; color: $text }
  text "Hardly visible" { at: 10, 60; font: $text_md; color: $panel }
}
