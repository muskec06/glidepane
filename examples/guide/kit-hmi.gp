// HMI controls of the kit (docs/guide/kit.md): navigation, values, time,
// date, status lights and alarms.
use "@kit"

screen KitHmi {
  size: 800, 480; fill: $bg
  out page: int = 0
  out speed: float = 1200
  out start: int = 450
  out day: int = 20261212
  out banner: bool = true
  in alarms: list<list<string>> = [
    ["alarm", "14:02", "Oven 2 over temperature", ""],
    ["warn", "13:55", "Filter due in 2 days", "acked"],
    ["ok", "13:40", "Door 3 closed", ""]
  ]
  event ack

  SideNav {
    at: 0, 52; size: 180, 428; current: page; on select: page = event.value
    items: ["Overview", "Recipes", "Alarms", "Settings"]
    icons: ["M4 12 L12 4 L20 12 M6 10 L6 20 L18 20 L18 10", "M5 4 L19 4 L19 20 L5 20 Z M9 9 L15 9 M9 13 L15 13", "M12 3 L22 20 L2 20 Z M12 10 L12 14", "M12 8 A4 4 0 1 0 12 16 A4 4 0 1 0 12 8"]
  }
  AlarmBanner { text: "Oven 2 over temperature"; time: "14:02"; shown: banner; on ack: banner = false }
  Stepper { at: 204, 72; label: "Spindle speed"; value: speed; min: 0; max: 3000; step: 100; unit: "rpm"; on change: speed = event.value }
  TimePicker { at: 204, 152; label: "Shift start"; value: start; minute_step: 15; on change: start = event.value }
  DatePicker { at: 424, 152; label: "Batch date"; value: day; on change: day = event.value }
  row {
    at: 424, 72; gap: 18
    StatusLamp { state: "ok"; label: "Line 1" }
    StatusLamp { state: "warn"; label: "Line 2" }
    Spinner { size: 24 }
  }
  StatusLamp { at: 424, 112; state: "off"; label: "Line 3 idle" }
  AlarmList { at: 204, 310; size: 576, 150; items: alarms; on ack: emit ack }
}
