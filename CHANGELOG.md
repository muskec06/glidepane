# Changelog

Each released version has a section here; its text is the GitHub Release's notes.

## 0.1.0

First release.

- The UI language: 12 elements, components, bindings, `if` and `repeat`, events,
  keyboard focus, text input, scrolling, overlays and themes.
- Motion in the language: tweens, springs, enter and leave effects, staggers,
  loops, screen transitions and animated theme switches.
- A kit of 37 components and 89 built-in icons (Lucide, ISC) with three themes
  (dark, light, contrast), built into the binary as `use "@kit"`.
- Hot reload in a window, a scene dump and six lints (text fit, WCAG contrast,
  target size, off-screen, image, unused).
- One `glidepane` binary: `check`, `lint`, `dump`, `render`, `run` (DRM/KMS with
  evdev touch and keyboard input, no compositor) and an MCP server
  (`glidepane mcp`).
- `glidepane run --stdin`: any program sets values, shows screens and reads
  the screen's events (with their values) as JSON lines.
- `Ring`: a ring or dial gauge of any size; `{n:02}` zero-padded numbers in
  strings; HoldButton held with Enter or Space.
- Translations: `strings` tables, one per language, switched at run time
  (`Ui::set_strings`, MCP tool `strings`, `{"strings": ...}` on stdin, `--strings`).
- `min`, `max`, `sum` and `avg` of a list.
- Password fields: `secret: true` on `field` and `TextField`.
- `glidepane fmt`: one layout for `.gp` files (whitespace only; `--check` for CI).
- Syntax highlighting for `.gp` files (a TextMate grammar for VS Code).
- Seven example apps: pump HMI, coffee kiosk, EV charger, thermostat, intercom, home energy monitor,
  device settings.
- Linux archives for x86_64, aarch64 and armv7 (glibc 2.31 or newer).
- A Yocto layer, `meta-glidepane`.
