# Getting started

Glidepane draws a screen written in a small language (`.gp` files). This page
builds two screens and the app around one of them. Every example on these
pages is a file in the repository that CI loads, checks for lints and renders
(`crates/glidepane/tests/docs.rs`); the pictures are those renders.

Next: [the kit](kit.md) · [motion](motion.md) · [tools](tools.md) ·
[on a board](board.md) · [MCP with an agent](../mcp.md) ·
[language reference](../ui-language-v0.md).

## 1. Build the command

Install a release as the [README](../../README.md#install) shows (archive,
.deb or `cargo install glidepane`, from 0.1.0), or build it from the repository
(Rust stable):

```bash
cargo build --release -p glidepane
```

The binary is `target/release/glidepane`; the examples below call it
`glidepane`. Release archives and .deb packages for x86_64,
aarch64 and armv7 Linux (glibc 2.31 or newer) come from the `release` workflow.

## 2. A first screen

<!-- file: examples/guide/hello.gp -->
```gp
// The first screen of docs/guide/getting-started.md.
use "@kit"

screen Hello {
  size: 360, 200; fill: $bg
  out count: int = 0

  text "Hello, Glidepane" { at: 24, 24; font: $text_xl 600; color: $text }
  text "Pressed {count} times" { at: 24, 70; font: $text_md; color: $dim }
  Button { at: 24, 120; label: "Press"; kind: "primary"; on click: count = count + 1 }
}
```

- `use "@kit"` loads the kit that is built into the binary: the theme tokens
  (`$bg`, `$text`, `$text_xl` ...) and 20 components such as `Button`.
- `out count` is a value the screen owns and the app can read.
- `on click: count = count + 1` changes it; the text that reads it redraws.

Check it, then draw it without a window:

```bash
glidepane check examples/guide/hello.gp
glidepane render examples/guide/hello.gp --png hello.png
```

`check` prints errors (file, line, column, a hint) and lints as JSON and exits
with 1 if there are any. `render` writes the screen as it is 1000 ms after
start:

![hello.gp](../../snapshots/guide_hello.png)

`glidepane fmt FILE...` lays files out in one
style (indentation, blank lines, trailing spaces; nothing else changes);
with `--check` it only lists the files it would change and exits with 1, for
CI:

```bash
glidepane fmt --check examples/guide/hello.gp
```

Editors: `.gp` highlighting for VS Code is in
[editors/vscode](../../editors/vscode/README.md).

To open hello.gp in a window (Linux X11 or Wayland), with hot reload:

```bash
cargo run --release -p glidepane --example dashboard -- --gp examples/guide/hello.gp
```

## 3. Values in and out, conditions, lists

<!-- file: examples/guide/status.gp -->
```gp
// The second screen of docs/guide/getting-started.md: values in and out,
// conditions and lists.
use "@kit"

screen Status {
  size: 420, 300; fill: $bg
  in temp: float = 21.5
  in alarms: list<string> = ["Door open", "Filter due"]
  out pump: bool = true
  out feed: float = 0.6

  text "Line 1" { at: 24, 20; font: $text_lg 600; color: $text }
  text "{temp:.1} °C" { at: 300, 24; font: $text_md; color: temp > 30 ? $danger : $dim }
  Toggle { at: 24, 64; on: pump; label: "Coolant pump"; on change: pump = event.value }
  Slider { at: 24, 104; value: feed; label: "Feed rate"; on change: feed = event.value }
  if !pump {
    text "Pump is off" { at: 24, 164; font: $text_sm 600; color: $warn; enter: fade 150ms }
  }
  column {
    at: 24, 196; gap: 6
    repeat a, i in alarms {
      row {
        gap: 8; align: start center; enter: fade 200ms, delay i * 40ms
        rect { size: 8, 8; radius: 4; fill: $warn }
        text "{i + 1}. {a}" { font: $text_sm; color: $text }
      }
    }
  }
}
```

- `in` values are set by the app (`temp`, `alarms`); `out` values are changed
  by the screen (`pump`, `feed`). Both have a type and a default.
- `"{temp:.1} °C"` formats a value into a string; `a ? b : c` chooses.
- `if` shows its children while the condition holds; `repeat a, i in alarms`
  builds one row per item. `enter` plays when they appear ([motion](motion.md)).
- `column` and `row` lay out their children with `gap`; `at` places an
  element in its parent.

![status.gp](../../snapshots/guide_status.png)

## 4. The app

A Rust app loads the screen, sets `in` values, sends input and reads `out`
values. The same screen in a window uses the same calls.

<!-- file: crates/glidepane/examples/guide_app.rs -->
```rust
//! The app side of examples/guide/status.gp (docs/guide/getting-started.md):
//! load the screen, feed it values, read what the user changed, render a PNG.
//! `cargo run -p glidepane --example guide_app -- /tmp/status.png`

use glidepane::demo::shared_fonts;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args().nth(1).ok_or("usage: guide_app <out.png>")?;
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide/status.gp");
    let mut ui = Ui::load(&file, None, shared_fonts()?).map_err(|e| format!("{e:?}"))?;

    // `in` values come from the app; the screen redraws what reads them.
    ui.set("temp", 31.2);
    // `out` values are changed by the screen; the app reads them.
    ui.pointer(40.0, 76.0, true); // press the pump toggle
    ui.pointer(40.0, 76.0, false);
    ui.frame(1000.0);
    println!("pump: {:?}", ui.get("pump"));

    let scene = ui.scene();
    let mut pm = Pixmap::new(scene.width, scene.height);
    CpuRenderer::new(Fonts::inter()?, 0).render(scene, &mut pm, &[scene.full_rect()]);
    std::fs::write(&out, pm.encode_png()?)?;
    Ok(())
}
```

```bash
cargo run -p glidepane --example guide_app -- status.png
```

It prints `pump: Some(Bool(false))`: the press on the toggle changed `pump`.
`ui.on("start", |ui| ...)` runs Rust code when the screen does `emit start`.
For `emit chosen(2)`, `ui.event_value()` in the callback gives the 2. The
same events reach other languages through `glidepane run --stdin`
([board guide](board.md#6-drive-it-from-your-program)).

## Where next

- [The kit](kit.md): every component with its properties and events.
- [Motion](motion.md): tweens, springs, enter and leave, themes.
- [Translations](translations.md): one `strings` table per language.
- [Tools](tools.md): hot reload, scene dump, lints and the MCP server.
- [On a board](board.md): the screen on a display without a desktop,
  touch, rotation, starting at boot, a Yocto image;
  [troubleshooting](troubleshooting.md).
- [MCP with an agent](../mcp.md): an agent writes, checks and looks at
  screens.
- [Language reference](../ui-language-v0.md): every element, property and
  rule.
