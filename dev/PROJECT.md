# Glidepane — project document

Working name. Free on crates.io, npm and PyPI on 2026-12-09; domain and
trademark not checked.

## 1. One sentence

A declarative GUI toolkit for embedded Linux and
desktop: a small UI language, a retained scene with a real animation system,
a GPU renderer and a fast CPU renderer that produce the same pixels, and
tooling that lets a person or an AI agent build and verify a screen without
a display.

## 2. Why

Measured on 2026-12-08 (results/2026-12-08-baseline-slint-flutter.json), the
same 800×480 dashboard in Slint 1.19 and Flutter 3.50 on a cloud VM without
GPU:

| | Slint | Flutter |
| --- | --- | --- |
| Size (x86_64) | 13.9 MB, one file | 24.4 MB bundle |
| First frame | 143 ms | 306 ms |
| Frame time, median / p99 | 3.1 / 5.2 ms | 18.8 / 25.2 ms |
| Memory | 19 MB (CPU renderer) – 134 MB (GL on CPU) | 248 MB |
| CPU-only full frame | 1.3 ms | no such path |
| Licence | GPLv3 or paid; free licence excludes embedded | BSD |

Correction (2026-12-09, step 05b): the Flutter column above was measured with
the generated runner's 1280×720 window. At 800×480 (one CI run with Slint and
Glidepane, results/2026-12-09-dashboard-window-ci.json) Flutter measured first
frame 181 ms, frame median 9.7 ms, 246 MB.

So: Slint is small and fast but has fewer effects and transitions; Flutter
is rich but heavy. Neither is built around an agent writing and checking the
UI. That gap is the project. Glidepane uses the same business model as Slint
and Qt (copyleft or a paid licence, see §12), so the licence is not a
selling point; quality, motion and tooling must be.

## 3. What "more advanced than Slint" means here (and what it does not)

Slint is years of work by a funded team. Glidepane does not try to match its
breadth (MCUs, four language bindings, IDE plugins, Windows/macOS/Android).
It tries to match it on the first and be better on the other four points, each with a measurable test:

1. **Small and fast:** at least Slint-class size, start-up and frame time
   on the reference screens (targets in §7).
2. **Motion and effects:** springs, keyframes, shared-element and page
   transitions, shadows, blur, gradients, clipped and transformed layers —
   Flutter-class visuals at Slint-class cost. Tested by a set of reference
   animations rendered by all three and compared frame by frame.
3. **Two renderers, one result:** GPU (GLES/Vulkan through wgpu) and CPU with
   dirty regions; both must match the same snapshots within a small tolerance.
4. **Verification built in:** headless rendering, deterministic time,
   snapshot tests, a machine-readable scene dump, layout lints (overflow,
   overlap, clipped text, low contrast), and an MCP server. An agent can
   write a screen, render it, read the problems, and fix them.
5. **Runtime-loaded UI:** screens and themes load and hot-reload from files,
   without compiling, on the device.

## 4. Who it is for

Makers of Linux-based devices with a screen; developers of Linux desktop
tools who want a small native binary; and, as the second project, the HMI
kit currently called Kadran, which will be built on Glidepane.

## 5. Competitors (checked with sources in docs/landscape.md, 2026-12-09)

| | Strength | Weakness for our goal |
| --- | --- | --- |
| Slint | Small, fast, own language, live preview, MCU to desktop | Licence for embedded (verified in the crate's licence text); fewer effects and transitions |
| Flutter (flutter-pi, flutter-elinux) | Best motion and widgets, hot reload, BSD | Heavy (measured above); embedded Linux is community-supported; Dart runtime |
| Qt / QML | Most complete, proven in cars and industry | Device licence cost, size |
| LVGL | Tiny, MIT, runs on MCUs | UI written in C; limited effects |
| Makepad | Rust, own DSL, shader-based, live editing | Young, small ecosystem, desktop/mobile focus |
| egui, iced, Xilem, Dioxus, GPUI, Floem, Freya | Rust-native, permissive | No embedded focus; no runtime-loaded UI language; little animation tooling |
| TouchGFX, Embedded Wizard, Crank Storyboard, Altia | Designer tools for HMIs | Commercial, closed, vendor-bound |

## 6. How it is built: reuse first

Writing text shaping, 2D rasterization, layout and windowing from scratch is
out of scope. Candidates (versions on crates.io, 2026-12-09; choice by
measurement in phase-0/03):

| Part | Candidates |
| --- | --- |
| 2D rendering, GPU | **vello_gpu 0.5** on wgpu 30 (D-008); femtovg 0.29 fallback; vello 0.12 dropped (D-005) |
| 2D rendering, CPU | **vello_cpu 0.5** (D-008) |
| Text | parley 0.14, cosmic-text 0.19 |
| Layout | taffy 0.16 (flexbox, grid) |
| Window and input | winit (X11, Wayland; no KMS); own DRM/KMS + GBM + EGL + libinput backend on devices, or the cage kiosk compositor |
| Accessibility | accesskit |

Glidepane's own code: the UI language and its loader, reactive properties,
the retained scene and dirty tracking, the animation engine, the component
set, the theme system, and the verification tooling.

```
 .gp files + theme ──► parser ──► component tree ──► reactive properties
                                         │                 ▲   app values, events
                                         ▼                 │   (Rust API, later C/Python, socket)
                    animation clock ──► scene (retained, dirty regions)
                                         │
                 ┌───────────────────────┼─────────────────────────┐
                 ▼                       ▼                         ▼
           GPU renderer            CPU renderer             scene dump + lints
        window · DRM/KMS         framebuffer · PNG         (for tests and agents)
```

## 7. Goals (targets, not measurements)

Set against the measured baseline, same screen, same machine:
- CPU renderer frame time within 2× of Slint's (≤ 2.6 ms median full frame).
- GPU-path frame time and memory below Flutter's by a wide margin.
- Release binary for the reference dashboard under 10 MB.
- First frame under 150 ms on the cloud VM.
- The reference animations look as good as Flutter's: judged by the user
  from side-by-side recordings.
Numbers on a real board (Raspberry Pi class) are a later, user-run [DEVICE] step.

## 8. Not goals (for now)

Microcontrollers · Windows, macOS, Android, iOS, web · bindings other than
Rust (C and Python come with the Kadran phase) · a visual editor · a full
desktop widget set (tree views, docking, rich text editing) · 3D.

## 9. Phases and gates

| Phase | Name | Gate (measured in CI on Linux) |
| --- | --- | --- |
| 0 | Proof | Reference dashboard rendered by Glidepane's own scene on CPU and GPU, headless and in a window under Xvfb; numbers next to the Slint/Flutter baseline; go / no-go |
| 1 | Engine | UI language v0, reactive properties, layout, text, animation engine; 10 reference animations compared with Slint and Flutter |
| 2 | Kit and tools | ~20 components, themes, hot reload, scene dump, lints, MCP server, docs |
| 3 | Devices | DRM/KMS, touch, arm64 builds, Yocto recipe, [DEVICE] measurements; integration with edgeslot/serveslot and the base Yocto image (scope set with the user) |
| 4 | Launch | Releases, README with measured numbers, announcement |
| then | HMI kit (formerly Kadran; new English name chosen at the Phase 2 gate; candidates free today: Gaugedeck, Dialdeck) |

## 10. Honest evaluation

- **The need is plausible, not proven**: a small toolkit with Flutter-class
  motion and built-in verification does not obviously exist (to be verified
  in 01). With a copyleft/commercial licence Glidepane competes with Slint
  head-on, so it has to win on features, not on price.
- **The size is large**: this is a multi-month effort even with heavy reuse.
  The realistic outcome after Phase 1 is "a focused engine that does the
  reference screens better than Slint", not "a Slint replacement".
- **Biggest risks**: (1) the UI language grows without end — keep v0 tiny;
  (2) the reused crates are young and change often — pin versions, wrap them
  behind our own traits; (3) no hardware in the session — every device claim
  stays "not measured" until the user runs it; (4) "looks professional" needs
  a designer's eye — reference designs come first, code second.
- **Kill criteria at the Phase 0 gate**: if the CPU renderer is more than 4×
  slower than Slint's, or the dashboard needs more than twice Slint's code,
  stop and build the HMI kit on Slint or Flutter instead.
- **Alternative to keep in mind**: building the HMI kit directly on Flutter
  (free) or Slint (paid) would reach a product sooner. Glidepane is the
  choice for independence and for owning what can be sold, at the price of time.

## 11. Decisions needed from the user before Phase 0

1. Done: name Glidepane; licence AGPL-3.0-only or commercial (D-004).
2. Done: extension for UI files `.gp` (D-019).
3. What edgeslot/serveslot and the base Yocto image provide, in two lines
   each, so Phase 3 can be planned (not needed before Phase 2).

## 12. Licence and business model (D-004; not legal advice)

- **Code licence:** AGPL-3.0-only. Anyone may use Glidepane in software they
  publish under a compatible open-source licence.
- **Commercial licence:** sold by the copyright holder (Mustafa Keceli) to
  those who ship closed-source products; also paid support. Terms and prices
  are the owner's decision and do not exist yet.
- **What keeps this possible:** (1) the owner holds the copyright of all
  Glidepane code — outside contributions are accepted only under a
  contributor agreement that allows relicensing (CONTRIBUTING.md);
  (2) every dependency is permissively licensed (MIT, Apache-2.0, BSD, Zlib,
  ISC), never GPL/LGPL/AGPL, so a commercial licence can cover the whole
  binary. `scripts/check.sh` enforces this from step 02.
- **Trade-off, stated plainly:** copyleft slows adoption compared with
  MIT/Apache, and AGPL is avoided by many companies outright. While there is
  a single copyright holder the licence can still be changed later (for
  example to MPL-2.0 or Apache-2.0 plus paid support); after accepting
  outside code without an agreement it cannot.
- `bench/` contains programs that use Slint (under its GPLv3 option) and
  Flutter (BSD); they are separate programs, not part of the library.
