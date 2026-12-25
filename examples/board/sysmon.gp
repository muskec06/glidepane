// A system monitor for a board, fed by sysmon.py over stdin:
//   python3 examples/board/sysmon.py | sudo glidepane run examples/board/sysmon.gp --stdin
// Values: load 0..1, memory 0..1, temperature °C (-1: none), network KiB/s.
use "@kit"

screen System {
  size: 800, 480; fill: $bg

  in host: string = "board"
  in uptime: string = "–"
  in cores: int = 1
  in cpu: float = 0
  in per_core: list<float> = []
  in history: list<float> = []
  in mem: float = 0
  in mem_text: string = "–"
  in temp: float = -1
  in rx: float = 0
  in tx: float = 0

  prop hot: bool = temp >= 75

  // header
  rect {
    at: 0, 0; size: 800, 52; fill: $panel
    rect { at: 0, 51; size: 800, 1; fill: $line }
    Icon { at: 18, 15; name: "activity"; size: 22; tone: $accent }
    text host { at: 50, 14; w: 400; font: $text_lg 700 }
    text "up {uptime}" { at: 560, 17; w: 220; align: end; font: $text_sm; color: $dim }
  }

  // processor
  rect {
    at: 16, 68; size: 300, 396; radius: $radius_lg; fill: $panel; border: 1 $line
    text "Processor" { at: 16, 14; font: $text_md 600 }
    text "{cores} cores" { at: 184, 16; w: 100; align: end; font: $text_sm; color: $dim }
    Ring {
      at: 70, 48; value: cpu; size: 160; thickness: 14; start: 135; sweep: 270
      tone: cpu > 0.9 ? $danger : cpu > 0.7 ? $warn : $accent
      label: "{cpu * 100:.0} %"; caption: "load"
    }
    column {
      at: 16, 228; w: 268; gap: 4
      repeat c, i in per_core {
        row {
          gap: 10; align: start center
          text "{i}" { w: 16; font: $text_sm; color: $dim }
          rect {
            size: 200, 8; radius: 4; fill: $line
            rect { size: 200 * clamp(c, 0, 1), 8; radius: 4; fill: c > 0.9 ? $danger : $accent }
          }
          text "{c * 100:.0}" { w: 32; align: end; font: $text_sm; color: $dim }
        }
      }
    }
  }

  // the last minute
  TrendChart {
    at: 332, 68; size: 452, 200
    series: [history]; names: ["Load"]; unit: "%"
    min: 0; max: 1; decimals: 1
    x_labels: ["-60 s", "-30 s", "now"]
  }

  // memory, temperature, network
  rect {
    at: 332, 284; size: 452, 180; radius: $radius_lg; fill: $panel; border: 1 $line
    text "Memory" { at: 16, 14; font: $text_sm 500; color: $dim }
    text mem_text { at: 236, 14; w: 200; align: end; font: $text_sm; color: $dim }
    ProgressBar { at: 16, 36; size: 420, 28; value: mem; label: "{mem * 100:.0} %" }

    text "Temperature" { at: 16, 84; font: $text_sm 500; color: $dim }
    Icon { at: 16, 108; name: "thermometer"; size: 22; tone: hot ? $danger : $dim }
    text temp < 0 ? "not reported" : "{temp:.0} °C" { at: 44, 108; font: $text_lg 700; color: hot ? $danger : $text }

    text "Network" { at: 236, 84; font: $text_sm 500; color: $dim }
    Icon { at: 236, 108; name: "wifi"; size: 22; tone: $dim }
    column {
      at: 264, 106; gap: 2
      text "↓ {rx:.0} KiB/s" { font: $text_sm 600 }
      text "↑ {tx:.0} KiB/s" { font: $text_sm 600 }
    }
  }
}
