// Motion in the language (docs/guide/motion.md). The app sets `open`.
use "@kit"

screen Motion {
  size: 440, 260; fill: $bg
  in open: bool = true
  in items: list<string> = ["Mix", "Fill", "Seal"]

  // a tween: every change of fill takes 200 ms
  rect { at: 20, 20; size: 60, 60; radius: $radius; fill: open ? $accent : $line; animate fill: 200ms ease-out }
  // a spring: keeps its speed when the target moves again
  rect { at: open ? 340 : 100, 20; size: 60, 60; radius: 30; fill: $warn; animate at: spring(snappy) }
  // enter and leave: when `open` changes
  if open {
    rect { at: 20, 100; size: 180, 40; radius: $radius_sm; fill: $panel; enter: fade 200ms, slide 0 20 200ms; leave: fade 150ms }
  }
  // a stagger: each item enters 40 ms after the one before
  column {
    at: 240, 100; gap: 8
    repeat item, i in items {
      text item { font: $text_md; color: $text; enter: fade 200ms, slide 20 0 200ms, delay i * 40ms }
    }
  }
  // a loop: 0 → 1 every 1200 ms, for busy indicators
  group {
    at: 20, 180; size: 400, 8; clip: true
    rect { size: 400, 8; radius: 4; fill: $line }
    rect { at: loop(1200ms) * 480 - 80, 0; size: 80, 8; radius: 4; fill: $accent }
  }
}
