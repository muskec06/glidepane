// Translations: one `strings` table per language, the same keys in each.
// `$key` is the text of the active table; the app switches it with
// `Ui::set_strings("tr")`, a `{"strings":"tr"}` line or the MCP tool.
use "@kit"

strings en {
  title: "Feed pump"
  flow: "Flow"
  start: "Start"
  stop: "Stop"
  running: "Running"
  stopped: "Stopped"
}

strings tr {
  title: "Besleme pompası"
  flow: "Debi"
  start: "Başlat"
  stop: "Durdur"
  running: "Çalışıyor"
  stopped: "Durdu"
}

screen Pump {
  size: 420, 220; fill: $bg
  event language
  in flow: float = 12.5
  out on: bool = true

  text $title { at: 24, 20; font: $text_lg 600; color: $text }
  text "{$flow}: {flow:.1} l/min" { at: 24, 64; font: $text_md; color: $dim }
  text on ? $running : $stopped { at: 24, 96; font: $text_sm 600; color: on ? $accent : $warn }
  Button { at: 24, 140; label: on ? $stop : $start; kind: on ? "secondary" : "primary"; on click: on = !on }
  Button { at: 300, 20; w: 44; label: "EN"; on click: emit language("en") }
  Button { at: 352, 20; w: 44; label: "TR"; on click: emit language("tr") }
}
