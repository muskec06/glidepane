# 01h — Screens that fit the display

**Goal:** One `.gp` screen looks right on displays of other sizes (D-058).

**Do**
- Scale: `Ui::set_scale(k)` draws the screen at k times its size (a root
  transform: layout, input and `root.w` stay in screen units). `glidepane run
  --scale auto|fit|K`: auto (default) is 1 when the screen fits the display,
  else the largest scale that fits; fit also scales up. Touch input is mapped
  back. `glidepane render --scale K` for pictures at 2x.
- Fill: `size: fill` on the first screen takes the display's size
  (`Ui::set_display(w, h)`; `--display WxH` for check, lint, dump, render;
  800x480 when none is given), so `row`, `column`, `grid`, `fill` and
  `root.w`/`root.h` lay it out.
- Tests (scaled pixels match, touch at scale, fill at two sizes, lint at
  both), docs, an example.

**Done when:** a screen renders at scale 2 with pixel sizes doubled and
picture equal to a 2x drawing, a `size: fill` screen lays out at 800x480 and
1280x800 without lints, and `run` on vkms scales a screen that does not fit.
**Out of scope:** window resizing (the window example), per-element DPI rules.
