# Glidepane

A declarative GUI toolkit for embedded Linux and desktop. Screens are written
in a small language (`.gp` files) with motion built in; a retained scene with
an animation engine draws them with a CPU renderer (and a GPU renderer that
produces the same pixels). A person or an AI agent can build, run and check a
screen without a display: render it to PNG, dump it as JSON, lint it, or drive
it over MCP.

**State: early (not released yet).** The install commands below work once
0.1.0 is published; until then build from source (`cargo build --release -p glidepane`).
Linux windows (X11, Wayland) and DRM/KMS (virtual display) are tested in CI;
macOS and Windows are not tested.

![The kit gallery in the dark theme](snapshots/themes_gallery_dark.png)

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

The .deb (`amd64`, `arm64`, `armhf`; fonts from `fonts-inter`):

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
- A kit of 36 components (a trend chart, a table, an on-screen keyboard and
  keypad, time and date pickers, alarms, hold-to-confirm buttons among them)
  and 89 built-in icons (Lucide, ISC) with
  three themes (dark, light, contrast), built
  into the binary as `use "@kit"`.
- Hot reload in a window; a scene dump; six lints (text fit, WCAG contrast,
  target size, off-screen, image, unused).
- One `glidepane` binary: `check`, `lint`, `dump`, `render` and an MCP
  server (`glidepane mcp`) with the same tools.
- `glidepane run FILE`: the screen on a display through DRM/KMS, no
  compositor, with touch screens and keyboards read from evdev (Linux;
  tested on the kernel's virtual display and virtual input devices).
- A Yocto layer, [`meta-glidepane`](yocto/meta-glidepane/README.md): the
  runtime, fonts and a boot unit in one `IMAGE_INSTALL` line (parse and
  fetch checked in CI; image build not measured).

Guides: [getting started](docs/guide/getting-started.md) ·
[kit](docs/guide/kit.md) · [motion](docs/guide/motion.md) ·
[tools](docs/guide/tools.md) · [example apps](docs/guide/examples.md) ·
[MCP server](docs/mcp.md). Every example in
them is a file that CI loads, lints and renders.

## Measured

| What | Result | Data |
| --- | --- | --- |
| `glidepane` release binary, x86_64 / aarch64 (glibc 2.31 and newer) | 5.0 / 3.9 MB | [results](results/2026-12-12-release-ci.json) |
| `glidepane` release binary, armv7 (glibc 2.31; built and tested under qemu, no board timing) | 4.1 MB | [results](results/2026-12-11-release-armv7-ci.json) |
| Process start to first frame on a display (DRM/KMS, virtual display, CI) | 15.9 ms | [results](results/2026-12-12-release-ci.json) |
| `check` of the kit gallery / `render` / an MCP session, process start to exit | 8.1 / 27 / 28 ms median (Xeon 2.1 GHz) | [results](results/2026-12-11-glidepane-cli-x86_64.json) |
| Hot reload of the kit gallery | 3.9 ms median, 7.7 ms p99 | [results](results/2026-12-10-reload-x86_64.json) |
| 10 reference animations in a window, Glidepane / Slint / Flutter (CI x86_64, Xvfb) | dropped frames 0 / 0 / 11; CPU 0.4–1.2 % / 2.3–6.5 % / 16–65 %; peak memory 19–21 / 122–129 / 232–246 MB | [results](results/2026-12-09-animations-ci.json) |

Numbers on real boards: not measured.

## Licence

Copyright (c) 2026 Mustafa Keceli.

Glidepane is licensed under the GNU Affero General Public License v3.0 only
([LICENSE](LICENSE)). A commercial licence for closed-source products is
planned; contact the author. Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md).

Built into the binary: 89 icons from [Lucide](https://lucide.dev) (ISC,
some derived from Feather, MIT;
[crates/glidepane-lang/LICENSE-lucide](crates/glidepane-lang/LICENSE-lucide)).
