# Glidepane

A declarative GUI toolkit for embedded Linux and desktop. Screens are written
in a small language (`.gp` files) with motion built in; a retained scene with
an animation engine draws them with a CPU renderer (and a GPU renderer that
produces the same pixels). A person or an AI agent can build, run and check a
screen without a display: render it to PNG, dump it as JSON, lint it, or drive
it over MCP.

**State: early (not released yet).** The install commands below work once
0.1.0 is published; until then build from source (`cargo build --release -p glidepane`).
Tested in CI: Linux windows (X11, Wayland) and DRM/KMS on the kernel's virtual
display. Not tested: real boards, macOS, Windows.

![The coffee kiosk example: a drink is picked, sized and brewed by touch](docs/media/kiosk.gif)

*The [kiosk example app](docs/guide/examples.md), drawn headlessly frame by
frame; the white rings mark the taps. Drink photos are AI-generated.*

## Install

Linux, x86_64, aarch64 or armv7, glibc 2.31 or newer. CI runs these commands
(the download aside) on clean Debian 11/12 and Ubuntu 22.04/24.04 images for
all three architectures.

The archive (fonts included, nothing else to install):

```bash
curl -LO https://github.com/muskec06/glidepane/releases/download/v0.1.0/glidepane-0.1.0-linux-x86_64.tar.gz
tar -xzf glidepane-0.1.0-linux-x86_64.tar.gz
./glidepane-0.1.0-linux-x86_64/glidepane render glidepane-0.1.0-linux-x86_64/examples/hello.gp --png hello.png
```

The .deb (`amd64`, `arm64`, `armhf`; fonts included):

```bash
curl -LO https://github.com/muskec06/glidepane/releases/download/v0.1.0/glidepane_0.1.0_amd64.deb
sudo apt install ./glidepane_0.1.0_amd64.deb
```

With Cargo (Rust 1.96 or newer; then `sudo apt install fonts-inter`, or set
`GLIDEPANE_FONTS` to a folder with the Inter files):

```bash
cargo install glidepane
```

Each release has a `SHA256SUMS` file: `sha256sum -c SHA256SUMS --ignore-missing`.

## On a board

On an arm64 or armhf board with a display (Debian or Ubuntu, no desktop
running), the .deb and one command put a screen on it through DRM/KMS, with
the touch screen and keyboard read directly:

```bash
sudo apt install ./glidepane_0.1.0_arm64.deb
sudo glidepane run /usr/share/glidepane/examples/hello.gp
```

The [board guide](docs/guide/board.md) covers rotation, touch, starting at
boot and [troubleshooting](docs/guide/troubleshooting.md). For a
Yocto image there is a layer, [`meta-glidepane`](yocto/meta-glidepane/README.md).
Tested on the kernel's virtual display and virtual input devices; real boards:
not measured.

## A screen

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

```bash
cargo build --release -p glidepane
target/release/glidepane check examples/guide/hello.gp
target/release/glidepane render examples/guide/hello.gp --png hello.png
```

## What exists

- The language: 12 elements, components, bindings, `if` and `repeat`,
  events, keyboard focus, text input, scrolling, overlays, themes
  ([reference](docs/ui-language-v0.md)).
- Motion in the language: tweens, springs, enter and leave effects,
  staggers, loops, screen transitions, animated theme switches.
- A kit of 37 components (a trend chart, a table, an on-screen keyboard and
  keypad, time and date pickers, alarms, hold-to-confirm buttons among them)
  and 89 built-in icons (Lucide, ISC) with
  three themes (dark, light, contrast), built
  into the binary as `use "@kit"`.
- Hot reload of edited `.gp` files in a running app (Rust API, shown by the
  dashboard example); a scene dump; six lints (text fit, WCAG contrast,
  target size, off-screen, image, unused).
- One `glidepane` binary: `check`, `lint`, `dump`, `render` and an MCP
  server (`glidepane mcp`) with the same tools.
- App images: `image "@name"` shows pixels the app sets (camera frames,
  photos); PNG and JPEG files.
- Seven example apps with their app logic in Rust: pump HMI, coffee kiosk, EV
  charger, thermostat, intercom with home controls, home energy monitor,
  device settings
  ([guide](docs/guide/examples.md)).
- `glidepane run FILE`: the screen on a display through DRM/KMS, no
  compositor, with touch screens and keyboards read from evdev (Linux;
  tested on the kernel's virtual display and virtual input devices).
  With `--stdin`, a program in any language sets values and reads events
  as JSON lines.
- A Yocto layer, [`meta-glidepane`](yocto/meta-glidepane/README.md): the
  runtime, fonts and a boot unit in one `IMAGE_INSTALL` line (an
  x86_64 scarthgap image is built and booted in QEMU in CI; arm64 images and
  real boards: not measured).

Editors: syntax highlighting for `.gp` in VS Code (and other editors that
read TextMate grammars): [editors/vscode](editors/vscode/README.md).

Guides: [getting started](docs/guide/getting-started.md) ·
[kit](docs/guide/kit.md) · [motion](docs/guide/motion.md) ·
[tools](docs/guide/tools.md) · [translations](docs/guide/translations.md) · [on a board](docs/guide/board.md) ·
[troubleshooting](docs/guide/troubleshooting.md) · [example apps](docs/guide/examples.md) ·
[MCP server](docs/mcp.md). Every example in
them is a file that CI loads, lints and renders.

## Measured

Every number links to the file it comes from; `python3 scripts/readme_numbers.py`
checks that each one is in that file.

| What | Result | Data |
| --- | --- | --- |
| `glidepane` binary, x86_64 / aarch64 / armv7 (release 0.1.0 build, glibc 2.31) | 5.6 / 4.5 / 4.6 MB | [results](results/2026-12-18-release-ci.json) |
| Release archive (fonts included), x86_64 / aarch64 / armv7 | 6.0 / 5.3 / 5.5 MB | [results](results/2026-12-18-release-ci.json) |
| .deb, amd64 / arm64 / armhf | 2.6 / 2.2 / 2.3 MB | [results](results/2026-12-18-release-ci.json) |
| Process start to first frame on a display, x86_64 / aarch64 (DRM/KMS, virtual display, CI) | 15.8 / 16.0 ms median | [results](results/2026-12-18-release-ci.json) |
| Install commands on clean Debian 11/12, Ubuntu 22.04/24.04 × 3 architectures | 12 passed, 0 failed | [results](results/2026-12-18-release-ci.json) |
| `check` of the kit gallery / `render` / an MCP session, process start to exit (Xeon 2.1 GHz) | 8.1 / 27 / 28 ms median | [results](results/2026-12-11-glidepane-cli-x86_64.json) |
| Hot reload of the kit gallery | 3.9 ms median, 7.7 ms p99 | [results](results/2026-12-10-reload-x86_64.json) |
| 10 reference animations in a window, Glidepane / Slint / Flutter (CI x86_64, Xvfb) | dropped frames 0 / 0 / 11; CPU 0.4–1.2 % / 2.3–6.5 % / 16–65 %; peak memory 19–21 / 122–129 / 232–246 MB | [results](results/2026-12-09-animations-ci.json) |

Numbers on real boards: not measured. How Glidepane compares with Slint, Qt,
Flutter and others on embedded Linux, with a source for each cell:
[landscape](docs/landscape.md).

## Planned

Not built yet, in no fixed order: measurements on real boards; a commercial
licence; publishing to crates.io (at the 0.1.0 release); an HMI kit on top of
Glidepane; translations, multi-line text and accessibility; hardware video
planes.

Security problems: please report them privately ([SECURITY.md](SECURITY.md)).

## Licence

Copyright (c) 2026 Mustafa Keceli.

Glidepane is licensed under the GNU Affero General Public License v3.0 only
([LICENSE](LICENSE)). A commercial licence for closed-source products is
planned; contact the author. Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md).

Built into the binary: 89 icons from [Lucide](https://lucide.dev) (ISC,
some derived from Feather, MIT;
[crates/glidepane-lang/LICENSE-lucide](crates/glidepane-lang/LICENSE-lucide)).
