// unused: a parameter, a prop and an `in` nothing reads.
component Tag(label: string, tone: color = #ffffff) rect {
  prop wide: bool = false
  size: 90, 30; fill: #303030
  text label { at: 8, 6; color: #ffffff }
}
screen S {
  size: 200, 100; fill: #101010
  in speed: float = 0
  Tag { at: 10, 10; label: "A" }
}
