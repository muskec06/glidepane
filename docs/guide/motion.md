# Motion

Motion is part of the language: a property says how it changes, and the
engine runs it on its own clock. Headless tests step that clock exactly, so a
motion can be checked frame by frame.

<!-- file: examples/guide/motion.gp -->
```gp
// Motion in the language (docs/guide/motion.md). The app sets `open`.
use "@kit"

screen Motion {
  size: 440, 260; fill: $bg
  in open: bool = true
  in items: list<string> = ["Mix", "Fill", "Seal"]

  // a tween: every change of fill takes 200 ms
  rect { at: 20, 20; size: 60, 60; radius: $radius; fill: open ? $accent : $line; animate fill: 200ms ease-out }
  // a spring: keeps its speed when the target moves again
  rect { at: open ? 340 : 100, 20; size: 60, 60; radius: 30; fill: $warn; animate at: spring(snappy) }
  // enter and leave: when `open` changes
  if open {
    rect { at: 20, 100; size: 180, 40; radius: $radius_sm; fill: $panel; enter: fade 200ms, slide 0 20 200ms; leave: fade 150ms }
  }
  // a stagger: each item enters 40 ms after the one before
  column {
    at: 240, 100; gap: 8
    repeat item, i in items {
      text item { font: $text_md; color: $text; enter: fade 200ms, slide 20 0 200ms, delay i * 40ms }
    }
  }
  // a loop: 0 → 1 every 1200 ms, for busy indicators
  group {
    at: 20, 180; size: 400, 8; clip: true
    rect { size: 400, 8; radius: 4; fill: $line }
    rect { at: loop(1200ms) * 480 - 80, 0; size: 80, 8; radius: 4; fill: $accent }
  }
}
```

![motion.gp at 1000 ms](../../snapshots/guide_motion.png)

## Tweens

`animate fill: 200ms ease-out` makes every change of `fill` a transition of
200 ms. Easings: `linear`, `ease-in`, `ease-out`, `ease-in-out`,
`cubic(a, b, c, d)`. Any property can be animated: colours, positions, sizes,
opacity, rotation. `animate fill: 120ms delay 30ms` starts later. A theme
token can be a duration: `animate fill: $fast`.

## Springs

`animate at: spring(snappy)` follows the target like a spring; when the
target moves again mid-way it keeps its speed instead of starting over.
Presets: `snappy`, `bouncy`, `smooth`, or `spring(stiffness, damping)`.

## Enter and leave

Children of `if` and `repeat` can play an effect when they appear and when
they go: `enter: fade 200ms, slide 0 20 200ms; leave: fade 150ms`. Effects:
`fade`, `slide dx dy`, `scale s`, each with a duration; several run together.
They play when the condition or the list changes, not when the screen is
built. In a `repeat item, i in list`, `delay i * 40ms` staggers the items.

## Loops

`loop(1200ms)` goes from 0 to 1 every 1200 ms, repeating; it is meant for
busy indicators (the sweeping band above, `ProgressBar { busy: true }`). The
screen redraws every frame while something reads a loop, and only then.

## Screens and themes

The app moves between the screens of a file with
`ui.show("Settings", Transition::Slide(300.0))` (also `Fade`, `Push`, `Pop`,
`SlideBack`, `None`) and between themes with `ui.set_theme("light", 300.0)`.

## Checking motion

Without a window, render a moment of a motion: `glidepane render FILE --at
150 --png out.png` draws the screen 150 ms after start. Over MCP an agent
steps the clock with the `frame` tool and takes a `screenshot` at each step
([tools](tools.md)).

Details: [language reference §7](../ui-language-v0.md).
