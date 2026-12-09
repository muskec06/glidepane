// The ten reference animations of bench/animations/README.md in the UI
// language; the harness sets `step` every 1500 ms.
theme dark {
  bg: #0c0f14; panel: #151a22; line: #232a35; text: #e8ecf2
  dim: #8591a3; accent: #2fd6a3; warn: #ffb547; danger: #ff5d5d
  family: "Inter"
}

screen Gauge {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop v: float = step % 2 == 1 ? 0.9 : 0.1
  animate v: 800ms ease-in-out
  path { d: arc(400, 240, 150, 135deg, 405deg); stroke: 20 $line round }
  path { d: arc(400, 240, 150, 135deg, 135deg + v * 270deg); stroke: 20 $accent round }
}

screen List {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop shift: float = step % 2 == 1 ? 60 : 0
  animate shift: 300ms ease-out
  if step % 2 == 1 {
    rect { at: 40, 70; size: 720, 50; radius: 8; fill: $accent; enter: fade 300ms, slide 0 -20 300ms }
  }
  repeat i in 6 {
    rect { at: 40, 70 + i * 60 + shift; size: 720, 50; radius: 8; fill: $panel }
  }
}

screen Page {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop x: float = step % 2 == 1 ? -800 : 0
  animate x: 400ms ease-in-out
  rect { at: x, 0; size: 800, 480; fill: $panel }
  rect { at: x + 800, 0; size: 800, 480; fill: $accent }
}

screen Card {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop w: float = step % 2 == 1 ? 600 : 200
  prop h: float = step % 2 == 1 ? 320 : 120
  animate w: spring(snappy)
  animate h: spring(snappy)
  rect { at: 100, 80; size: w, h; radius: 16; fill: $panel; border: 1 $line }
}

screen Spring {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop x: float = step % 2 == 1 ? 640 : 100
  animate x: spring(bouncy)
  rect { at: x, 210; size: 60, 60; radius: 30; fill: $accent }
}

screen Cascade {
  size: 800, 480; fill: $bg
  in step: int = 0
  // durations must be literal in v0, so each tile has its own property
  prop on: float = step % 2 == 1 ? 1 : 0
  prop a0: float = on
  animate a0: 200ms linear
  prop a1: float = on
  animate a1: 260ms linear
  prop a2: float = on
  animate a2: 320ms linear
  prop a3: float = on
  animate a3: 380ms linear
  prop a4: float = on
  animate a4: 440ms linear
  prop a5: float = on
  animate a5: 500ms linear
  prop a6: float = on
  animate a6: 560ms linear
  prop a7: float = on
  animate a7: 620ms linear
  rect { at: 40, 200; size: 80, 80; radius: 12; fill: alpha($accent, a0) }
  rect { at: 132, 200; size: 80, 80; radius: 12; fill: alpha($accent, a1) }
  rect { at: 224, 200; size: 80, 80; radius: 12; fill: alpha($accent, a2) }
  rect { at: 316, 200; size: 80, 80; radius: 12; fill: alpha($accent, a3) }
  rect { at: 408, 200; size: 80, 80; radius: 12; fill: alpha($accent, a4) }
  rect { at: 500, 200; size: 80, 80; radius: 12; fill: alpha($accent, a5) }
  rect { at: 592, 200; size: 80, 80; radius: 12; fill: alpha($accent, a6) }
  rect { at: 684, 200; size: 80, 80; radius: 12; fill: alpha($accent, a7) }
}

screen Ring {
  size: 800, 480; fill: $bg
  in step: int = 0
  prop p: float = step % 2 == 1 ? 1 : 0
  animate p: 1000ms linear
  path { d: arc(400, 240, 120, 0deg, 360deg); stroke: 16 $line }
  path { d: arc(400, 240, 120, 270deg, 270deg + p * 360deg); stroke: 16 $accent round }
}

screen Toast {
  size: 800, 480; fill: $bg
  in step: int = 0
  if step % 2 == 1 {
    rect {
      at: 220, 400; size: 360, 56; radius: 12; fill: $panel; border: 1 $line
      enter: fade 250ms, slide 0 40 250ms; leave: fade 200ms
      text "Saved" { at: 20, 0; h: fill; align: start center; font: 16 600 }
    }
  }
}

component Bar(i: int, step: int) rect {
  prop bh: float = 20 + 300 * abs(sin(step * 37deg + i * 53deg))
  animate bh: 400ms ease-in-out
  at: 60 + i * 58, 420 - bh; size: 40, bh; radius: 4; fill: $accent
}

screen Chart {
  size: 800, 480; fill: $bg
  in step: int = 0
  repeat i in 12 { Bar { i: i; step: step } }
}

screen Theme {
  size: 800, 480; fill: $bg
  in step: int = 0
  rect {
    size: 800, 480; fill: step % 2 == 1 ? #f4f6fa : #0c0f14
    animate fill: 300ms linear
    repeat i in 6 {
      rect {
        at: 40 + (i % 3) * 250, 60 + floor(i / 3) * 190; size: 220, 160; radius: 14
        fill: step % 2 == 1 ? #ffffff : #151a22; animate fill: 300ms linear
        text "Panel {i + 1}" {
          at: 20, 20; font: 18 600
          color: step % 2 == 1 ? #0c0f14 : #e8ecf2; animate color: 300ms linear
        }
      }
    }
  }
}
