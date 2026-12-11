// contrast: white on a dark panel; a disabled component is exempt.
component Chip(label: string, disabled: bool = false) rect {
  size: 90, 30; fill: #888888
  text label { at: 8, 6; color: disabled ? #707070 : #000000 }
}
screen S {
  size: 200, 100; fill: #101010
  rect { at: 0, 0; size: 200, 40; fill: #202020
    text "Running" { at: 10, 10; color: #ffffff }
  }
  Chip { at: 10, 50; label: "Off"; disabled: true }
}
