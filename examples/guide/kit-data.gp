// Data components of the kit (docs/guide/kit.md): a trend and a table, fed
// by the app through `in` values.
use "@kit"

screen KitData {
  size: 800, 480; fill: $bg
  in temp: list<float> = [61, 62, 64, 63, 66, 68, 67, 70, 72, 71, 74, 73]
  in limit: list<float> = [65, 65, 66, 66, 67, 68, 68, 69, 70, 70, 71, 72]
  in batches: list<list<string>> = [
    ["B-1021", "Mix", "284", "OK"], ["B-1022", "Fill", "280", "OK"], ["B-1023", "Seal", "12", "Stopped"],
    ["B-1024", "Mix", "301", "OK"], ["B-1025", "Fill", "296", "OK"], ["B-1026", "Seal", "290", "OK"]
  ]
  out row: int = 2

  TrendChart {
    at: 20, 20; size: 760, 210; title: "Oven temperature"; unit: "°C"; min: 55; max: 80
    series: [temp, limit]; names: ["Zone 1", "Set point"]; x_labels: ["08:00", "09:00", "10:00", "11:00"]; limits: [76]
  }
  Table {
    at: 20, 250; size: 760, 210; columns: ["Batch", "Step", "Parts", "State"]
    widths: [200, 200, 160, 176]; aligns: ["start", "start", "end", "start"]
    rows: batches; selected: row; on select: row = event.value
  }
}
