// On-screen keyboard and keypad of the kit (docs/guide/kit.md): a touch
// screen without a physical keyboard. The keys go to the focused field.
use "@kit"

screen KitKeyboard {
  size: 800, 480; fill: $bg
  out name: string = "Işık"
  out qty: string = "42"
  event save

  TextField { at: 20, 20; value: name; label: "Operator"; placeholder: "Name"; on change: name = event.value }
  TextField {
    at: 340, 20; w: 160; value: qty; label: "Quantity"
    on change: qty = event.value
    on submit: emit save
  }
  Keypad { at: 540, 20; key_w: 56; key_h: 40 }
  Keyboard { at: 0, 254; layout: "tr" }
}
