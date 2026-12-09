# 07 — Ten reference animations, three toolkits

**Goal:** Measure motion against Slint and Flutter on the same machine.

**Read:** bench/ (protocol), 06's primitives.

**Do**
- bench/animations/: 10 short animations (list in the step's first commit:
  e.g. gauge sweep, list insert, page slide, card expand, spring drag
  release, staggered fade, progress ring, toast, chart update, theme switch)
  in Glidepane, Slint and Flutter, 800x480.
- CI: frame times, dropped frames, CPU and memory per animation per toolkit;
  frame dumps at fixed times for Glidepane.
- Side-by-side video per animation (ffmpeg under Xvfb) as an artifact.

**Done when:** one results file with all 30 runs; videos uploaded.
**Out of scope:** judging the look ([SCREEN]: the user watches the videos at the gate).
