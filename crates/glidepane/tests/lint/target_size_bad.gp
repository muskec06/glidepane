// target-size: a 16 x 16 px button.
screen S {
  size: 200, 100; fill: #101010
  out n: int = 0
  rect { at: 10, 10; size: 16, 16; fill: #ffffff; on click: n = n + 1 }
}
