// off-screen: inside the screen, or cut off on purpose by a clipping group.
screen S {
  size: 200, 100; fill: #101010
  rect { at: 110, 10; size: 80, 40; fill: #303030 }
  group { at: 0, 60; size: 200, 40; clip: true
    rect { at: 150, 0; size: 80, 40; fill: #303030 }
  }
}
