// The animation primitives of the language on one screen (phase-1/06a).
// `on` switches every one of them; tests step the clock exactly.
screen Motion {
  size: 400, 200; fill: #000000
  in on: bool = false

  // tween of a colour
  rect { at: 10, 10; size: 60, 60; fill: on ? #ffffff : #ff0000; animate fill: 200ms linear }
  // spring of a position (also a layout property)
  rect { at: on ? 300 : 80, 10; size: 40, 40; radius: 8; fill: #00ff00; animate at: spring(snappy) }
  // enter: fade and slide
  if on { rect { at: 10, 100; size: 60, 60; fill: #0000ff; enter: fade 200ms, slide 0 40 200ms } }
  // leave: scale and fade
  if !on { rect { at: 100, 100; size: 60, 60; fill: #ffff00; leave: scale 0.5 200ms, fade 200ms } }
  // group effects: opacity, rotation, clip
  group {
    at: 200, 100; size: 80, 80; opacity: 0.5; rotate: 45deg; clip: true
    rect { at: -20, 0; size: 120, 40; fill: #ffffff }
  }
}
