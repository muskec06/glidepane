// Two screens for the page transition (phase-1/06c): the app calls
// `ui.show("Settings", Transition::Slide(300.0))` on `open`.
screen Home {
  size: 400, 200; fill: #aa0000
  event open
  rect { at: 150, 70; size: 100, 60; radius: 8; fill: #ffffff; on click: emit open }
}

screen Settings {
  size: 400, 200; fill: #0000aa
  event back
  rect { at: 20, 20; size: 60, 40; fill: #00ff00; on click: emit back }
}
