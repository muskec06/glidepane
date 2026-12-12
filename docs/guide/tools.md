# Tools

A screen can be built and checked without looking at it: by a person in a
terminal, by CI, or by an AI agent over MCP. One binary does all of it; the
command and the MCP server call the same functions
(`crates/glidepane/src/session.rs`). Results are JSON on stdout, messages on
stderr. Exit code 0: done; 1: load errors, lints or a failure while running;
2: wrong use (unknown command or flag, missing value). `glidepane -V` prints
the version.

## Check and render

```bash
glidepane check examples/guide/hello.gp
glidepane render examples/guide/hello.gp --png hello.png --at 1000
```

`check` reports load errors (file, line, column, message, hint) and lints;
both commands take `--screen NAME` and `--theme NAME`, and `--display WxH`
(the display a `size: fill` screen takes; default 800x480). `render --scale
K` draws K times the size (a PNG for a 2x display). They exit with 1 when
there are errors or lints, 2 on a usage error. A command reads only the folder
of its file and below it (and the built-in `@kit`).

## On a display without a compositor

```bash
sudo glidepane run examples/guide/hello.gp
```

draws the screen straight to the display through DRM/KMS (Linux): two
buffers flipped on vblank, only damaged regions redrawn. Options: `--device
/dev/dri/cardN`, `--mode WxH` (default: the display's preferred mode),
`--rotate 0|90|180|270`, `--scale auto|fit|K` (auto: shrink a screen that
does not fit, else 1; fit: as large as fits; a `size: fill` screen takes the
display size), `--theme`, `--screen`; Ctrl-C (also on the
grabbed keyboard), SIGTERM or SIGHUP stops it and gives the display back. It
needs the DRM master (root, or no compositor running). It draws in XRGB8888,
or XBGR8888 or RGB565 when the display offers only those.
Touch screens (devices marked as direct input, not touchpads) and keyboards
under `/dev/input` are found and read directly (the first finger is the
pointer; nothing stays hovered after a lift; an unplugged device is dropped);
`--input /dev/input/eventN` names them, `--touch-rotate` turns a panel
mounted differently from the display, `--no-input` reads none. Events the
screen emits print as `{"event":"name"}` lines. Measured on the kernel's
virtual display (vkms, CI x86_64 and arm64): frame interval p99 16.7–16.8 ms
at 60 Hz, render p99 0.12 ms for an animated kit screen; touch and keys
tested through virtual devices (uinput)
([results](../../results/2026-12-12-kms-vkms-ci.json)). Real boards: not
measured.

For a Yocto image, the layer in [`yocto/meta-glidepane`](../../yocto/meta-glidepane/README.md)
adds the runtime, the Inter fonts and a systemd unit that runs a screen at
boot: `IMAGE_INSTALL:append = " glidepane-demo"`. CI parses it on scarthgap
and whinlatter and fetches its sources; a full image build: not measured.

## Hot reload

In a window, edited `.gp` files are reloaded while the app runs:

```bash
cargo run --release -p glidepane --example dashboard -- --gp examples/guide/status.gp
```

Save the file and the screen changes; values of the same name and type
(`in`, `out`, `prop`), the shown screen, the theme and the app's handlers are
kept. A file with an error keeps the old screen and prints the error. From
Rust: `ui.files_changed()` and `ui.reload(now)`. Measured: median 2.2 ms for
the reference dashboard, 3.9 ms for the kit gallery
([results](../../results/2026-12-10-reload-x86_64.json)).

## Scene dump

```bash
glidepane dump examples/guide/hello.gp
```

The shown screen as JSON: its values, the theme, and the element tree with
each element's kind, component and parameters, layout box `[x, y, w, h]`,
text, resolved properties, what each binding reads
(`"color": ["$text"]`) and its input state. An agent reads it instead of a
picture to see where things are and why. From Rust: `ui.dump()`.

## Lints

<!-- file: examples/guide/lint-bad.gp -->
```gp
// A screen with two lints (docs/guide/tools.md): run `glidepane lint` on it.
use "@kit"

screen Crowded {
  size: 240, 120; fill: $bg
  text "A long label that does not fit" { at: 10, 10; size: 120, 20; font: $text_md; color: $text }
  text "Hardly visible" { at: 10, 60; font: $text_md; color: $panel }
}
```

```bash
glidepane lint examples/guide/lint-bad.gp
```

reports two lints, each with the rule, the element, its box and what to do:
`text-fit` (the text needs 186 x 17 px, its box is 120 x 20) and `contrast`
(1.10:1, WCAG AA needs 4.5:1). The rules:

| Rule | Checks |
| --- | --- |
| `text-fit` | a text needs more room than its box |
| `contrast` | text against what is drawn below it, WCAG 2 AA (4.5:1; 3:1 for large text) |
| `target-size` | something that takes clicks, drags or keys is smaller than 24 x 24 px (WCAG 2.2 AA) |
| `off-screen` | a box is partly or fully outside the screen (not inside a `scroll` or a clipping group) |
| `image` | an `image` has no picture (a file that cannot be read or decoded, an app image not set) |
| `unused` | a parameter, declaration, `in` or `prop` that nothing reads |

Lints check the screen as it is at that moment (`--at MS`, `--theme`). Every
example in the repository is free of lints, the kit in every theme. From Rust:
`ui.lint()`.

## MCP server

```bash
glidepane mcp --allow-dir examples/guide
```

speaks MCP on stdin and stdout. An agent loads a screen, sets values, clicks,
presses keys, steps the clock, and gets screenshots, dumps and lints back; it
can then edit the file and load it again. For Claude Code:

```bash
claude mcp add glidepane -- glidepane mcp --allow-dir /path/to/screens
```

Files are read only inside the allowed folders; nothing is fetched from the
network. The tools and their arguments: [docs/mcp.md](../mcp.md).
