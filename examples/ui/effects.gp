// Drop shadow on a rect and blur on a group (phase-1/06b).
screen Effects {
  size: 300, 150; fill: #ffffff
  rect { at: 20, 20; size: 100, 80; radius: 12; fill: #3366ff; shadow: 6 8 16 #00000080 }
  group {
    at: 160, 20; size: 120, 100; blur: 8
    rect { at: 20, 20; size: 80, 60; fill: #ff3300 }
  }
}
