// Example app: a home energy monitor, 800 x 480. Solar panels, a battery,
// the house and the grid. The app side, with a simulated day, is
// crates/glidepane/examples/apps/energy.rs:
//   cargo run -p glidepane --example apps -- energy
// The app sets the powers (kW, grid > 0 is import), the battery charge and
// today's totals; the screen picks the battery mode.
use "@kit"

component Flow(icon: string, title: string, value: string, sub: string = "", tone: color = $accent, active: bool = true) rect {
  size: 176, 92; radius: $radius_lg; fill: $panel; border: 1 (active ? alpha(tone, 0.6) : $line)
  animate border: $base
  rect {
    at: 14, 14; size: 32, 32; radius: 16; fill: alpha(tone, active ? 0.18 : 0.08)
    Icon { at: 7, 7; name: icon; size: 18; tone: active ? tone : $dim }
  }
  text title { at: 56, 14; font: $text_sm 500; color: $dim }
  text sub { at: 56, 32; w: 108; font: $text_sm; color: $dim }
  text value { at: 14, 56; w: 150; font: $text_lg 700; color: active ? $text : $dim }
}

screen Energy {
  size: 800, 480; fill: $bg

  in clock: string = "12:00"
  in solar: float = 0
  in house: float = 0
  in battery: float = 0
  in grid: float = 0
  in soc: float = 0.5
  in solar_trend: list<float> = []
  in house_trend: list<float> = []
  in produced: float = 0
  in used: float = 0
  in imported: float = 0
  in exported: float = 0
  out mode: int = 0
  event mode_changed

  prop own: float = used > 0 ? clamp(1 - imported / used, 0, 1) : 1

  // header
  rect {
    at: 0, 0; size: 800, 52; fill: $panel
    rect { at: 0, 51; size: 800, 1; fill: $line }
    Icon { at: 18, 15; name: "zap"; size: 22; tone: $accent }
    text "Energy" { at: 50, 14; font: $text_lg 700 }
    text "Today" { at: 140, 18; font: $text_sm 500; color: $dim }
    text clock { at: 690, 15; w: 90; align: end; font: $text_md 600; color: $dim }
  }

  // where the power goes now
  grid {
    at: 16, 68; columns: 2; gap: 12
    Flow { icon: "sun"; title: "Solar"; value: "{solar:.1} kW"; sub: solar > 0.05 ? "producing" : "no sun"; tone: $warn; active: solar > 0.05 }
    Flow { icon: "house"; title: "Home"; value: "{house:.1} kW"; sub: "using"; tone: $accent }
    Flow {
      icon: "battery-charging"; title: "Battery"; value: "{abs(battery):.1} kW"
      sub: battery > 0.05 ? "charging" : battery < -0.05 ? "discharging" : "idle"
      tone: $accent; active: abs(battery) > 0.05
    }
    Flow {
      icon: "zap"; title: "Grid"; value: "{abs(grid):.1} kW"
      sub: grid > 0.05 ? "importing" : grid < -0.05 ? "exporting" : "idle"
      tone: grid > 0.05 ? $danger : $accent; active: abs(grid) > 0.05
    }
  }

  // the battery
  rect {
    at: 16, 276; size: 364, 188; radius: $radius_lg; fill: $panel; border: 1 $line
    Ring { at: 12, 28; value: soc; size: 128; thickness: 12; start: 135; sweep: 270; label: "{soc * 100:.0} %"; caption: "battery" }
    text "Mode" { at: 152, 20; font: $text_sm 500; color: $dim }
    Segmented { at: 152, 42; items: ["Self use", "Backup"]; selected: mode; on select: { mode = event.value; emit mode_changed } }
    text mode == 0 ? "Covers the home first" : "Keeps 80 % for outages" { at: 152, 98; w: 196; font: $text_sm; color: $dim }
    text mode == 0 ? "Reserve 10 %" : "Reserve 80 %" { at: 152, 120; w: 196; font: $text_sm 600; color: $text }
  }

  // the last hours
  TrendChart {
    at: 396, 68; size: 388, 220
    series: [solar_trend, house_trend]; names: ["Solar", "Home"]; unit: "kW"
    min: 0; max: 8; decimals: 0
    x_labels: ["-6 h", "-3 h", "now"]
  }

  // today
  rect {
    at: 396, 304; size: 388, 160; radius: $radius_lg; fill: $panel; border: 1 $line
    text "Today" { at: 16, 14; font: $text_md 600 }
    Icon { at: 340, 14; name: "leaf"; size: 20; tone: $accent }
    grid {
      at: 16, 46; size: 356, 100; columns: 3; gap: 8
      repeat v in [["Produced", "{produced:.1} kWh"], ["Used", "{used:.1} kWh"], ["Self-supplied", "{own * 100:.0} %"], ["Bought", "{imported:.1} kWh"], ["Sold", "{exported:.1} kWh"]] {
        column {
          gap: 2
          text v[0] { font: $text_sm; color: $dim }
          text v[1] { font: $text_md 600 }
        }
      }
    }
  }
}
