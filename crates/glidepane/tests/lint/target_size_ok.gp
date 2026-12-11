// target-size: 24 x 24 px is enough; a small element without input is fine.
screen S {
  size: 200, 100; fill: #101010
  out n: int = 0
  rect { at: 10, 10; size: 24, 24; fill: #ffffff; on click: n = n + 1 }
  rect { at: 50, 10; size: 8, 8; fill: #ffffff }
}
