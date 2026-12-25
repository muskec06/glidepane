# Translations

One `strings` table per language, with the same keys in each. `$key` is the
text of the active table, alone or inside a string; the first table is
active.

<!-- file: examples/guide/strings.gp -->
```gp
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
```

![strings.gp](../../snapshots/guide_strings.png)

Switch the language:

- from Rust: `ui.set_strings("tr")` (returns false for an unknown table;
  `ui.strings()` and `ui.strings_tables()` tell what there is);
- on a board, a line on stdin of `glidepane run --stdin`: `{"strings": "tr"}`;
- from an agent: the MCP tool `strings`, or `"strings"` in `load`;
- on the command line: `--strings tr` for `check`, `lint`, `dump`, `render`
  and `run`.

The screen above asks for a language with its `language` event; the app
answers with `set_strings`. Every `$key` changes in the same frame.

```bash
glidepane render examples/guide/strings.gp --strings tr --png pump-tr.png
glidepane lint examples/guide/strings.gp --strings tr
```

Lint each table: a longer translation can overflow its box, and `lint`
checks the active one.

Rules, checked when the files load:

- every table defines the same keys, and a key only once;
- a value is one text in quotes, without `{...}` (put values together in
  the screen: `"{$flow}: {flow:.1} l/min"`);
- a key is not also a theme token.

Not yet: plural forms, and number or date formats per language.
