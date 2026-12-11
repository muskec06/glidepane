// unused: everything declared is read (an `out` is read by the app).
component Tag(label: string, tone: color = #ffffff) rect {
  prop wide: bool = len(label) > 4
  size: wide ? 120 : 90, 30; fill: #303030
  text label { at: 8, 6; color: tone }
}
screen S {
  size: 200, 100; fill: #101010
  in speed: float = 0
  out clicks: int = 0
  Tag { at: 10, 10; label: "Speed {speed}" }
}
