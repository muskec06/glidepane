// Pictures: PNG and JPEG files next to the screen, with `fit`
// (docs/ui-language-v0.md §3). An app shows its own pixels (a camera, a
// decoded video, a map) with `image "@name"` and Ui::set_image.
use "@kit"

screen Pictures {
  size: 800, 480; fill: $bg
  text "Pictures" { at: 24, 20; font: $text_lg 600; color: $text }
  row {
    at: 24, 64; gap: 16
    column {
      gap: 8
      image "images/hills.jpg" { size: 240, 150; fit: cover }
      text "JPEG, cover" { font: $text_sm; color: $dim }
    }
    column {
      gap: 8
      rect {
        size: 240, 150; fill: $panel; radius: $radius_sm
        image "images/hills.png" { fit: contain }
      }
      text "PNG, contain" { font: $text_sm; color: $dim }
    }
    column {
      gap: 8
      image "images/hills.png" { size: 240, 150; fit: fill }
      text "PNG, fill" { font: $text_sm; color: $dim }
    }
  }
  image "images/hills.jpg" { at: 24, 260 }
  text "Natural size: 320 x 200" { at: 360, 270; font: $text_md; color: $text }
}
