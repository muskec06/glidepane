# Glidepane UI language, v0

The reference of the language as built: `crates/glidepane-lang` parses and
checks everything on this page, and its tests load every example here. File
extension: `.gp`. A gentler start: [getting started](guide/getting-started.md).

v0 is deliberately small. It describes screens
that an app fills with values and that send events back. It is not a
programming language: no user-defined functions, no loops other than
`repeat` over a finite list or count, and every expression terminates.

## 1. A file at a glance

```gp
use "theme.gp"

component Tile(label: string, value: string, unit: string, tone: color = $text) rect {
  fill: $panel; radius: 14; border: 1 $line
  column {
    padding: 14; gap: 4
    text label { color: $dim; font: 12 500 }
    row {
      gap: 5; align: start end
      text value { color: tone; font: 26 600 }
      text unit { color: $dim; font: 13 }
    }
  }
}
```

- A file holds `use` lines, then any number of `theme`, `strings`, `component` and
  `screen` declarations.
- A screen sets its size in screen units (`size: 800, 480`), or takes the
  size of the display with `size: fill` (800 x 480 when there is none; the
  tools take `--display WxH`). Lay such a screen out with `fill` sizes and
  `grow` (examples/guide/fill.gp). The screen is drawn at a scale (`render
  --scale`, `run --scale`); input stays in screen units.
- Inside a block, items are separated by a newline or `;`.
- `//` starts a comment to the end of the line.

## 2. Declarations

| Declaration | Meaning |
| --- | --- |
| `use "path.gp"` | Loads another file's declarations. The path is relative to the current file and must stay inside the allowed folders (§9). `use "@kit"` loads the kit built into the app (theme, input, display, overlay; one part: `"@kit/input.gp"`). |
| `theme name { token: value ... }` | Design tokens: colors, sizes, durations, fonts. Referenced as `$token`, also as an `animate` duration (`animate fill: $fast`), as is a `duration` parameter (`animate p: time linear`). The first theme is active; the app switches with `Ui::set_theme(name, ms)`: colour tokens move linearly in `ms`, other tokens change at once, and animated properties take the new values without their own motion. A tween of 0 ms is no motion. All themes of an app must define the same tokens. |
| `strings name { key: "text" ... }` | Translations: one table per language, every value one text in quotes (no `{...}`). Referenced as `$key` like a token, also inside a string (`"{$flow}: {f:.1}"`). The first table is active; the app switches with `Ui::set_strings(name)` (MCP tool `strings`, stdin line `{"strings": name}`, `--strings` on the command line), and every `$key` changes at once. All tables define the same keys; a key may not also be a theme token. |
| `component Name(params) base { ... }` | A reusable element. `base` is one of the elements of §3; the body sets its properties and adds children. Parameters have a type and an optional default. |
| `screen Name { ... }` | What the app shows. It declares the app interface (§5) and is the root of the tree. |

Component names start with an upper-case letter, element names with a
lower-case letter. A component may not use itself, directly or indirectly.

## 3. Elements (12)

| Element | Positional argument | Children | Main properties |
| --- | --- | --- | --- |
| `group` | — | yes | `opacity`, `clip`, `rotate`, `scale`, `origin`, `blur` |
| `rect` | — | yes | `fill`, `radius`, `border`, `shadow` |
| `text` | the string | no | `color`, `font: size [weight] [family]`, `align`, `wrap`, `lines` |
| `field` | its text | no | `color`, `font`, `placeholder`, `secret` (dots for the characters, no copy or cut; the value itself stays app data), `caret`, `selection`; `on change`, `on submit` |
| `scroll` | — | yes | `axis` (`vertical`, `horizontal`), `thumb`; `on change` (`event.value`, `event.max`) |
| `path` | — | no | `d` (a path value), `fill`, `stroke` |
| `image` | a PNG or JPEG file path, or `"@name"` (an app image) | no | `fit` (`contain`, `cover`, `fill`) |
| `row`, `column` | — | yes | `gap`, `padding`, `align`; children may set `grow` |
| `grid` | — | yes | `columns`, `rows`, `gap`, `padding`; children may set `cell` |
| `repeat` | `i in 3`, `item in list` or `item, i in list` (i: index) | yes | — (its children are repeated) |
| `if` | a condition | yes | — (children exist only while the condition is true) |

Every element also has `at: x, y`, `size: w, h` (or `w`, `h`), `visible`, `hold` (a duration for `on hold`),
the read-only states `pressed` and `hovered`, and event handlers (§6).
`animate`, `enter` and `leave` (§7) apply to any element.
`shadow: dx dy blur color` (rect) and `blur: r` (group) take blur radii as in
CSS (a Gaussian with standard deviation r / 2).

**Placement.** In `group`, `rect`, components and `screen`, children are
placed with `at` (default `0, 0`). In `row`, `column` and `grid`, the layout
places them and `at` is an error. A size that is not set is the natural
size: measured text for `text`, the image size for `image`, the size of the
content for the layouts, and the rest of the parent's box for `group` and
`rect`. `fill` as a width or height means "to the parent's edge".
`parent.w`, `parent.h` name the parent's size, `w`, `h` the element's own.

**Images**. A path is relative to the file the `image` is
written in and must stay inside the allowed folders. `fit: contain` (the
default) shows all of the picture, centred; `cover` fills the box and
clips; `fill` stretches. `image "@camera"` shows pixels the app sets with
`Ui::set_image("camera", pixmap)` (the MCP tool `image` takes a file):
a camera, a video the app decodes, a map. An update redraws only the box of
the elements showing it. Glidepane decodes no video itself.
Text without `color` or a family uses the theme tokens `text` and
`family` when the theme defines them; the default font size is 14.

## 4. Values

| Type | Literals | Notes |
| --- | --- | --- |
| `float`, `int` | `12`, `0.5`, `-3` | lengths are logical pixels; no unit |
| `bool` | `true`, `false` | |
| `string` | `"Line 3"`, `"{round(shown * 3000)} rpm"` | `{expr}` interpolates; `{expr:.1}` sets decimals; `{expr:02}` gives at least 2 digits before the point, zeros in front (`07`), `{expr:03.1}` both; `{{` is a brace |
| `color` | `#2fd6a3`, `#2fd6a355`, `transparent` | |
| `brush` | a color, `linear(angle, color, color, ...)`, `radial(color, color, ...)` | |
| `angle` | `135deg` | |
| `duration` | `120ms`, `1.5s` | |
| `percent` | `25%` | only as a function argument |
| `path` | from functions only: `arc`, `line`, `polyline`, `plot`, `plot_area`, `svg("M0 0 L10 10")`, `icon("power")` (a built-in icon, docs/guide/kit.md) | |
| `list<T>` | `[1, 2, 3]` | from the app or literals; no list operations in v0 besides `len`, `repeat` and `list[i]` (nothing past the end) |

**Expressions:** `+ - * / %`, comparison, `&& || !`, `c ? a : b`,
property access `a.b`, calls of built-in functions only. Built-ins:
`round floor ceil abs min max clamp sin cos len`, lists `min(list) max(list)
sum(list) avg(list) find(list, value)`, colors `darker lighter mix
alpha`, paths `arc(cx, cy, r, from, to) line(p, q) polar(cx, cy, r, angle)
polyline(points) plot(values, w, h [, min, max]) plot_area(values, w, h [, min, max])
svg(string)` (`plot`: `min` at the bottom, `max` at the top; 0 and 1 when
left out).

**Several values in one property** are written with spaces or commas:
`border: 1 $line`, `stroke: 16 tone round`, `at: 20, 64`, `padding: 0 20`.
An operator always continues the expression, so `0 -10` is `-10`; write
`0 (-10)` for two values.

## 5. Bindings and the app interface

```gp
screen Dashboard {
  in rpm: float = 0.42          // set by the app
  in samples: list<float>
  out selected: int = 0         // set by the screen, read by the app
  prop shown: float = rpm       // local; follows rpm
  event toggle, recipe          // events the screen may send
  // elements of the screen follow
}
```

- A property whose value is an expression is a **binding**: it updates when
  anything it reads changes, and only the elements that read it are
  redrawn (the scene's dependency tracking of Phase 0).
- `in` properties are written by the app only; `out` and `prop` by the
  screen's handlers; `out` is readable by the app.
- A cycle between bindings is a load error with the cycle printed.
- Hot reload: `Ui::files_changed` compares the stamps (time,
  size) of every file read; `Ui::reload` checks the files again and rebuilds
  the UI. It keeps the `in` and `out` values whose type did not change, the
  built screens, the current screen, the theme and the app's callbacks;
  `prop` values, focus and scroll offsets start again. A file with errors
  keeps the old UI and returns the errors. The window example checks every
  250 ms.

## 6. Events

```gp
Button { label: "Stop"; on click: emit stop }
rect { on click: { selected = 2; emit select } }
```

- Handlers: `on click`, `on press`, `on release`, `on hover`, `on leave`,
  `on drag` (pointer moves while the element is pressed, also outside its box),
  `on hold` (the element was pressed for its `hold` time, default 600 ms, with
  the pointer still on it; once per press).
- Statements: `emit name` or `emit name(value)` (the name must be declared
  with `event`), `name = expr` (an `out` or `prop`), and `key expr`,
  which sends a key to the focused element as `Ui::key` does
  (a character, or a key name below). Keys are delivered in order after the
  handlers of the event have run; a `key` in a handler that runs while
  such keys are delivered is dropped, so keys cannot loop. A property
  named `key` is still assigned with `key = ..`.
- Inside a handler, `event.x` and `event.y` are the pointer in the element's
  own coordinates; in the handler of a component's event, `event.value` is
  the emitted value.
- A screen's events go to the app (`{"event": "name"}`). A component's
  events go to `on name` where the component is used, e.g.
  `Toggle { on: pump; on change: pump = event.value }`; unhandled ones are
  dropped.
- `input: false` keeps an element drawn but out of pointer input (disabled
  controls); `input: true` written out makes an element without handlers
  take the pointer, so `hovered` and `pressed` work on it.
- `pressed` and `hovered` are true on the element under the pointer and its
  ancestors up to the nearest component root.
- Keyboard: `focusable: true` lets an element take the focus,
  by pressing it or with Tab / Shift+Tab (tree order of the shown screen,
  wrapping; hidden and non-focusable elements are skipped). Pressing
  elsewhere clears it, except on an element with `keep_focus: true`
  (the keys of an on-screen keyboard). `focused` is true inside the component (or screen)
  whose element has the focus; `on focus` and `on blur` run when it moves.
  Keys go to the focused element as `on key` with `event.key`: `Enter`,
  `Space`, `Escape`, `Backspace`, `Delete`, `Tab`, `ArrowLeft`,
  `ArrowRight`, `ArrowUp`, `ArrowDown`, `Home`, `End`, or the character,
  with `Shift+` (named keys) or `Ctrl+` in front. `Enter` and `Space` also
  click it. The app sends keys with `Ui::key`. A keyboard that reports
  letting go calls `Ui::key_down`, `Ui::key_repeat` and `Ui::key_up`
  instead: Enter or Space held on a focused element with `on hold` presses
  it like a finger (`pressed` is true, `on hold` runs after its time).
- `scroll { size: 300, 200; column { ... } }` clips its children and moves
  them by its offset: the wheel scrolls the innermost scroll
  under the pointer (`Ui::wheel`); a press that moves 6 px scrolls instead
  of clicking (not on elements with `on drag`) and keeps its speed after
  release, slowing down (time constant 325 ms); the offset stays between 0
  and the children's extent minus the box. A thin thumb shows while it
  moves. Elements scrolled out of the box take no input. The app's page
  stack uses `Ui::show(name, Transition::Push(ms))` and `Transition::Pop(ms)`.
- Overlays: `layer: overlay` draws an element (and its
  children) above the rest of the screen, outside the clips, transforms and
  fades of its parents (their `if` conditions still hold); overlays take the
  pointer before other elements, a later overlay before an earlier one.
  `root.w`, `root.h` are the screen's size, `parent.x`, `parent.y` the
  parent's position on it: `at: -parent.x, -parent.y; size: root.w, root.h`
  covers the screen. `on outside` runs on a press outside the element and
  outside the overlays inside it (close a menu on a click elsewhere).
- `field value { on change: value = event.value }` is one line of editable
  text. It shows `value`, so the handler must store the new
  text. It is focusable unless `focusable: false`; a press places the caret,
  a drag selects. Keys: characters, `Space`, `Backspace`, `Delete`, arrows,
  `Home`, `End` (with `Shift+` to select), `Ctrl+a`, `Ctrl+c`, `Ctrl+x`,
  `Ctrl+v` (the clipboard is the app's: `Ui::clipboard`,
  `Ui::set_clipboard`); `Enter` runs `on submit`. At most 4096 characters;
  control characters are dropped. The caret does not blink.
- A handler reads `prop`s as of the events before it, not as of the last
  frame (two key presses between frames both count).

## 7. Animation

```gp
prop shown: float = value
animate shown: 1000ms ease-in-out      // a tween on every change
animate fill: 120ms
animate at: spring(snappy)             // snappy, bouncy, smooth, or spring(stiffness, damping)
if open { rect { enter: fade 200ms, slide 0 20 200ms; leave: fade 150ms } }
```

- `animate prop: timing` makes every change of `prop` a transition. It
  works on element properties and `prop` values; an `in` or `out` value is
  an error (animate a `prop` computed from it).
  Timings: a duration with an easing (`linear ease-in ease-out ease-in-out
  cubic(a, b, c, d)`), or a spring (keeps velocity when the target moves;
  stiffness 1..1000000, damping 0..1000).
- `enter` / `leave` on children of `if` and `repeat`: `fade`, `slide dx dy`,
  `scale s`, each with a duration; several run together.
  They play when the element's conditions change (not when the screen is
  built), with CSS `ease-out`; `slide` starts (enter) or ends (leave) at
  the offset, `scale` around the element's centre.
- `delay 40ms` among the `enter` / `leave` effects, or after a tween
  (`animate fill: 120ms ease-out delay 30ms`), starts it later; staggers:
  `enter: fade 200ms, delay i * 40ms` in a `repeat item, i in list`.
- `loop(1200ms)` is 0 → 1 every 1200 ms, repeating (busy indicators). The
  screen redraws every frame while something reads it.
- A motion starts with the first frame that sees the change.
- `repeat` over a list that can change (it reads an `in`, `out`, `prop` or
  parameter) builds slots, at least 32 and twice the first length (most
  1000); slot `i` shows while `i < len(list)`, so items `enter` and `leave`
  as the list grows and shrinks (by position, not by identity).
- The children of a false `if` (and hidden repeat slots) take no layout
  space; `visible: false` keeps it. An element that leaves keeps its last box.
- Time is the engine clock: headless tests step it exactly (Phase 0).
- Screens of the same files change with the app's `ui.show("Settings",
  Transition::Slide(300.0))` (also `Fade`, `SlideBack`, `None`); keyframes,
  sequences are Rust API (`Animator`) in v0.

## 8. The reference dashboard in v0

The 800x480 screen of bench/ (Slint: bench/slint-dash/ui/dashboard.slint).
Its themes (tokens and the themes `dark`, `light` and `contrast`),
`theme.gp`:

```gp
// Themes of the kit. Every theme defines the same tokens; the
// app picks one at run time (`Ui::set_theme`). Colours: surfaces bg, panel,
// line; text, dim; accent and on_accent (text and marks on an accent fill);
// warn, danger; shadow; press (pressed fill under text). Shape: radius (controls), radius_sm (fields, menus),
// radius_lg (cards, dialogs). Space: gap (inside a control), pad (inside a
// card). Type: family, text_sm, text_md, text_lg, text_xl. Motion: fast
// (hover, press), base (enter, leave), slow (values).

theme dark {
  bg: #0c0f14; panel: #151a22; line: #232a35; text: #e8ecf2
  dim: #8591a3; accent: #2fd6a3; on_accent: #06231a; warn: #ffb547; danger: #ff5d5d
  shadow: #000000; press: #232a35
  family: "Inter"
  radius: 10; radius_sm: 8; radius_lg: 14
  gap: 10; pad: 16
  text_sm: 12; text_md: 14; text_lg: 18; text_xl: 32
  fast: 120ms; base: 150ms; slow: 300ms
}

theme light {
  bg: #f4f6f9; panel: #ffffff; line: #d5dbe3; text: #141a23
  dim: #525d6c; accent: #00664e; on_accent: #ffffff; warn: #8a5300; danger: #a81c1c
  shadow: #3b4656; press: #d5dbe3
  family: "Inter"
  radius: 10; radius_sm: 8; radius_lg: 14
  gap: 10; pad: 16
  text_sm: 12; text_md: 14; text_lg: 18; text_xl: 32
  fast: 120ms; base: 150ms; slow: 300ms
}

// High contrast: black and white, yellow accent, square corners, larger
// type, no motion.
theme contrast {
  bg: #000000; panel: #000000; line: #ffffff; text: #ffffff
  dim: #e0e0e0; accent: #ffd400; on_accent: #000000; warn: #ff9e00; danger: #ff4040
  shadow: #000000; press: #3a3a3a
  family: "Inter"
  radius: 2; radius_sm: 2; radius_lg: 4
  gap: 12; pad: 18
  text_sm: 13; text_md: 15; text_lg: 20; text_xl: 34
  fast: 0ms; base: 0ms; slow: 0ms
}
```

`dashboard.gp`:

```gp
use "@kit/theme.gp"

component Tile(label: string, value: string, unit: string, tone: color = $text) rect {
  fill: $panel; radius: 14; border: 1 $line
  column {
    padding: 14; gap: 4
    text label { color: $dim; font: 12 500 }
    row {
      gap: 5; align: start end
      text value { color: tone; font: 26 600 }
      text unit { color: $dim; font: 13 }
    }
  }
}

component Button(label: string, primary: bool = false, tone: color = $accent) rect {
  radius: 12; border: 1 (primary ? transparent : $line)
  fill: primary ? (pressed ? darker(tone, 25%) : tone) : (pressed ? $line : $panel)
  animate fill: 120ms
  text label { w: fill; h: fill; align: center center; color: primary ? #06231a : $text; font: 15 600 }
}

component Gauge(value: float, caption: string) rect {
  fill: $panel; radius: 14; border: 1 $line
  prop shown: float = value
  animate shown: 1000ms ease-in-out
  prop end: angle = 135deg + shown * 270deg
  prop tone: color = shown > 0.85 ? $danger : shown > 0.7 ? $warn : $accent
  animate tone: 300ms
  group {
    at: (parent.w - 230) / 2, 22; size: 230, 230
    path { d: arc(115, 115, 95, 135deg, 405deg); stroke: 16 $line round }
    path { d: arc(115, 115, 95, 135deg, end); stroke: 16 tone round }
    path { d: line(polar(115, 115, 52, end), polar(115, 115, 78, end)); stroke: 3 $text round }
    text "{round(shown * 3000)}" { at: 0, 82; w: fill; align: center; font: 44 700 }
    text "RPM" { at: 0, 136; w: fill; align: center; color: $dim; font: 13 500 }
  }
  text caption { at: 0, parent.h - 34; w: fill; align: center; color: $dim; font: 13 }
}

screen Dashboard {
  size: 800, 480; fill: $bg
  in rpm: float = 0.42
  in samples: list<float>
  in temperature: string = "68.4"
  in pressure: string = "4.2"
  in output: string = "1 284"
  in clock: string = "14:32"
  in running: bool = true
  event toggle, recipe, alarms, stop

  // status bar
  row {
    size: fill, 48; padding: 0 20; gap: 10; align: start center
    text "Line 3 · Spindle A" { font: 16 600 }
    group { grow: 1 }
    rect {
      size: 96, 26; radius: 13; fill: running ? #12352b : #3a2a12
      row {
        padding: 0 10; gap: 7; align: start center
        rect { size: 8, 8; radius: 4; fill: running ? $accent : $warn }
        text running ? "Running" : "Paused" { color: running ? $accent : $warn; font: 12 600 }
      }
    }
    text clock { color: $dim; font: 14 }
  }
  rect { at: 0, 47; size: fill, 1; fill: $line }

  Gauge { at: 20, 64; size: 290, 316; value: rpm; caption: "Spindle speed · limit 3000" }

  Tile { at: 326, 64; size: 146, 84; label: "Temperature"; value: temperature; unit: "°C" }
  Tile { at: 484, 64; size: 146, 84; label: "Pressure"; value: pressure; unit: "bar" }
  Tile { at: 642, 64; size: 138, 84; label: "Output"; value: output; unit: "pcs"; tone: $accent }

  // vibration chart
  rect {
    at: 326, 160; size: 454, 220; fill: $panel; radius: 14; border: 1 $line
    text "Vibration, last 60 s" { at: 16, 12; color: $dim; font: 12 500 }
    text "mm/s" { at: 16, 12; w: parent.w - 32; align: end; color: $dim; font: 12 }
    repeat i in 3 { rect { at: 16, 62 + i * 48; size: parent.w - 32, 1; fill: $line } }
    group {
      at: 16, 40; size: 422, 164
      path { d: plot_area(samples, w, h); fill: linear(180deg, #2fd6a355, #2fd6a300) }
      path { d: plot(samples, w, h); stroke: 2 $accent round }
    }
  }

  row {
    at: 20, 396; size: 760, 64; gap: 12
    Button { grow: 1; label: running ? "Pause" : "Start"; primary: true; on click: emit toggle }
    Button { grow: 1; label: "Recipe"; on click: emit recipe }
    Button { grow: 1; label: "Alarms"; on click: emit alarms }
    Button { grow: 1; label: "Stop"; primary: true; tone: $danger; on click: emit stop }
  }
}
```

Size (lines that are not blank or comments, counted by
`python3 scripts/count_gp_lines.py`): see results/2026-12-09-language-v0-lines.json.
The chart paths are built in the file (`plot`, `plot_area`) from the
`samples` list, where Slint receives two path strings built in Rust.

## 9. Untrusted input

A `.gp` file and a theme are data, possibly written by an agent or a third
party. The loader:

- executes nothing: there are no user functions, no shell, no `eval`;
  expressions only call the built-ins of §4;
- opens no network connection; `image` and `use` take file paths only (a
  URL is an error);
- reads files only inside the folders the app allows (default: the folder
  of the screen file); `..` that leaves them and symlinks that point out of
  them are errors;
- has limits, each a load error with the file position: file size 1 MB,
  nesting depth 64, 20 000 elements after expanding components and
  `repeat`, `repeat` count 10 000 per instance, 256 `use` files, string
  length 64 KB, images 16 megapixels;
- keeps evaluation bounded: no recursion (component cycles are errors),
  binding cycles are errors, list sizes from the app are capped by the
  same element limit.

## 10. Errors

Every error has the file, line and column, the source line with a caret,
and a hint, for example:

```
dashboard.gp:42:15: unknown property `colour` on `text`
  text "RPM" { colour: $dim }
               ^^^^^^ did you mean `color`?
```

The same errors are available as JSON for agents (`glidepane check
--json`, planned).

## 11. Grammar (EBNF)

```ebnf
file        = { use } { theme | strings | component | screen } ;
use         = "use" STRING NL ;
theme       = "theme" IDENT "{" { token SEP } "}" ;
strings     = "strings" IDENT "{" { IDENT ":" STRING SEP } "}" ;
token       = IDENT ":" value ;
component   = "component" UIDENT "(" [ param { "," param } ] ")" ELEMENT block ;
param       = IDENT ":" type [ "=" expr ] ;
screen      = "screen" UIDENT block ;
block       = "{" { item SEP } "}" ;
item        = decl | animate | handler | property | child ;
decl        = ( "in" | "out" | "prop" ) IDENT ":" type [ "=" expr ]
            | "event" IDENT { "," IDENT } ;
animate     = "animate" IDENT ":" timing ;
timing      = DURATION [ easing ] | "spring" "(" ( IDENT | expr "," expr ) ")" ;
easing      = "linear" | "ease-in" | "ease-out" | "ease-in-out"
            | "cubic" "(" expr "," expr "," expr "," expr ")" ;
handler     = "on" IDENT ":" ( statement | "{" { statement SEP } "}" ) ;
statement   = "emit" IDENT [ "(" expr ")" ] | "key" expr | IDENT "=" expr ;
property    = IDENT ":" value ;                      (* incl. enter, leave *)
value       = term { [ "," ] term } ;
term        = expr ;                                 (* juxtaposed terms: see §4 *)
child       = ELEMENT [ expr ] [ block ]
            | UIDENT [ block ]
            | "repeat" IDENT [ "," IDENT ] "in" expr block
            | "if" expr block ;
type        = "float" | "int" | "bool" | "string" | "color" | "brush"
            | "angle" | "duration" | "path" | "list" "<" type ">" ;
expr        = or [ "?" expr ":" expr ] ;
or          = and { "||" and } ;
and         = cmp { "&&" cmp } ;
cmp         = sum [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) sum ] ;
sum         = prod { ( "+" | "-" ) prod } ;
prod        = unary { ( "*" | "/" | "%" ) unary } ;
unary       = [ "!" | "-" ] postfix ;
postfix     = primary { "." IDENT | "[" expr "]" } ;   (* "[" right after the value, no space *)
primary     = NUMBER [ UNIT ] | STRING | COLOR | "true" | "false"
            | "$" IDENT | IDENT [ "(" [ expr { "," expr } ] ")" ]
            | "[" [ expr { "," expr } ] "]" | "(" expr ")" ;
ELEMENT     = "group" | "rect" | "text" | "path" | "image"
            | "row" | "column" | "grid" ;
UNIT        = "deg" | "ms" | "s" | "%" ;
SEP         = NL | ";" ;
```

## 12. Not in v0

User-defined functions; styles or selectors; two-way bindings; list
operations (filter, map, sort); multi-line text editing; IME composition;
overscroll bounce; scroll offsets set from the language;
scrolling; timers in the language; plural forms and number formats per
language; accessibility properties
(Phase 2, with accesskit); custom shaders; 3D; images from URLs; any I/O
besides reading the files of §9. Each needs its own step and a reason.

## 13. Written by agents

The language is meant to be written and fixed by an AI agent as well as by
a person. What that asks of the design, and where it is met:

- **Small and in one place:** this document is the whole language; an
  agent can hold it in context. The syntax is close to Slint, QML and CSS,
  which agents already read well.
- **One way to say a thing:** no styles or selectors, no inheritance
  chains, no user functions; what you read is what is drawn.
- **Errors an agent can act on:** file:line:column, a hint, and the same
  errors as JSON.
- **A scene dump:** `Ui::dump()` (and `glidepane dump FILE
  [--at MS]`)
  gives the shown screen as JSON: its declarations' values, the theme, and
  the element tree with each element's kind, component and parameters,
  layout box `[x, y, w, h]`, text, resolved properties, what each binding
  reads (`"fill": ["hovered", "$accent"]`) and input state (handlers,
  focusable, focused, hovered, pressed). Elements out of the layout (a
  false `if`, an unused repeat slot) are only counted (`hidden`). Golden
  file: snapshots/dump_controls.json.
- **Lints:** `Ui::lint()` (and `glidepane lint FILE`, exit 1
  when there are any) checks the shown screen as it is now:
  `text-fit` (a text needs more than its box), `contrast` (text against
  what is drawn below it under WCAG 2 AA: 4.5:1, 3:1 for large text;
  disabled components exempt), `target-size` (an element that takes clicks,
  drags or keys under 24 x 24 px, WCAG 2.2 AA), `off-screen` (a box partly
  or fully outside the screen, unless inside a `scroll` or a clipping
  group), `image` (an `image` with no picture: a file that cannot be read
  or decoded, or an app image not set yet), `unused` (a component parameter or declaration, or a screen's
  `in` or `prop`, that nothing reads; with `file:line:col`). Every example
  screen is free of lints; the kit screens in every theme.
- **A closed loop:** the `glidepane` command (`check`, `lint`,
  `dump`, `render`) and an MCP server with the same functions
  ([docs/mcp.md](mcp.md)); guides in [docs/guide](guide/getting-started.md).
- **A machine-readable schema:** every element, property, type and default
  as JSON (`glidepane_lang::schema_json()`), generated from the parser's own
  tables, so the documentation and the parser cannot disagree.
- **A formatter (planned):** one canonical layout of a file, so an
  agent's edits produce small diffs.
