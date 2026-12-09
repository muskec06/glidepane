# Ten reference animations (phase-1/07)

The same ten animations in Glidepane, Slint and Flutter, 800x480, measured
under Xvfb in CI. Each app has one input, `step` (an integer), which the
harness increments every 1500 ms starting at 1500 ms; every animation is a
function of `step` (odd = state B, even = state A), so it runs back and forth.

Colours: background #0c0f14, panel #151a22, line #232a35, text #e8ecf2,
accent #2fd6a3, warn #ffb547. Easing names are CSS ones.

| # | Name | What moves | Timing |
| --- | --- | --- | --- |
| 1 | gauge | arc 135°..405° (r 150, stroke 20, centre 400,240) end = 135° + v·270°, v 0.1 ↔ 0.9 | 800 ms ease-in-out |
| 2 | list | 6 rows (40, 70+i·60, 720x50); on odd steps a new row enters at the top (fade + slide from y −20) and the others move down 60 px | 300 ms ease-out |
| 3 | page | two 800x480 panels side by side (panel, accent); odd = second in view (x −800) | 400 ms ease-in-out |
| 4 | card | card at 100,80 grows from 200x120 to 600x320 | spring: stiffness 300, damping 22 (Glidepane `snappy`) |
| 5 | spring | ball (60x60, radius 30) moves x 100 ↔ 640 at y 210 | spring: stiffness 180, damping 10 (`bouncy`) |
| 6 | cascade | 8 tiles (40+i·92, 200, 80x80) fade in/out; tile i takes 200 + 60·i ms | linear |
| 7 | ring | progress ring (r 120, stroke 16, centre 400,240) end = 270° + p·360°, p 0 ↔ 1 | 1000 ms linear |
| 8 | toast | 360x56 toast at 220,400 enters (fade + slide up 40) on odd steps, leaves (fade) on even | 250 ms enter, 200 ms leave, ease-out |
| 9 | chart | 12 bars (60+i·58, bottom 420, 40 wide); height 20 + 300·abs(sin(step·37° + i·53°)) | 400 ms ease-in-out |
| 10 | theme | full-screen background, 6 panels and their text switch dark ↔ light colours | 300 ms linear |

Measured per animation and toolkit (bench/animations/run.py): frame time,
frame interval and dropped frames (interval > 25 ms while moving), CPU % of
one core, RSS; Glidepane also writes frame dumps at fixed times.
