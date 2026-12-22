# Landscape check

A research note written before the first line of code; kept as written,
so its plans ("03 decides") are the plans of then. What was built and
measured since: the [README](../README.md) and `results/`.

Checked 2026-12-09 against primary sources: vendor documentation, licence
texts, READMEs and crate sources. Every claim links its source. Where a page
did not load or nothing was found, the entry says "not verified" or "not found".
Nothing here was measured.
Machine-readable copy: `results/2026-12-09-landscape.json`.

Pages that did not load: st.com TouchGFX (503), Crank (429/522), the Embedded
Wizard Raspberry Pi page (404), the Qt for MCUs licensing page (404).

## 1. Competitors

The five points are the project's goals: (a) small and fast on Pi-class boards,
(b) Flutter-class motion and effects, (c) GPU and CPU renderers with matching
output, (d) built-in verification (headless rendering, deterministic time,
snapshots, scene dump, lints), (e) runtime-loaded UI with hot reload on the device.

| Product | (a) | (b) | (c) | (d) | (e) | Embedded licence |
| --- | --- | --- | --- | --- | --- | --- |
| Slint 1.19 | yes: [LinuxKMS](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_linuxkms/) (marked experimental), software renderer | partial: `animate`, states; springs/keyframes not in docs; `backdrop-blur` Skia only ([Rectangle](https://docs.slint.dev/latest/docs/slint/reference/elements/rectangle/)) | no: software renderer lacks rotation/scale and layer opacity ([common](https://docs.slint.dev/latest/docs/slint/reference/common/)) | partial: [testing backend](https://docs.rs/i-slint-backend-testing) renders no pixels; screenshot tests internal | partial: [interpreter](https://docs.slint.dev/latest/docs/rust/slint_interpreter/); live preview "should not ship" ([docs](https://docs.slint.dev/latest/docs/slint/guide/tooling/live-preview/)) | GPLv3, or royalty-free 2.0 which "does not permit … Embedded Systems" ([text](https://raw.githubusercontent.com/slint-ui/slint/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md)), or a royalty per device ([Software 3.0](https://raw.githubusercontent.com/slint-ui/slint/master/LICENSES/LicenseRef-Slint-Software-3.0.md), [pricing](https://slint.dev/pricing): "from $1.00 per device") |
| Flutter | community embedders only: [flutter-pi](https://github.com/ardera/flutter-pi) (one developer), [Sony flutter-elinux](https://github.com/sony/flutter-elinux) ("non-official"), [Toyota ivi-homescreen](https://github.com/toyota-connected/ivi-homescreen/); custom embedders "we do not support" ([doc](https://github.com/flutter/flutter/blob/main/docs/engine/Custom-Flutter-Engine-Embedders.md)); heavy in our baseline | yes: springs, Hero, route transitions ([animations](https://docs.flutter.dev/ui/animations)) | no CPU renderer found | partial: [golden tests](https://api.flutter.dev/flutter/flutter_test/matchesGoldenFile.html) | no: [rfw](https://pub.dev/packages/rfw) limited; hot reload debug only ([doc](https://docs.flutter.dev/tools/hot-reload)) | BSD-3-Clause, free |
| Qt Quick / QML | yes: [EGLFS, KMS, LinuxFB, Wayland](https://doc.qt.io/qt-6/embedded-linux.html) | mostly: [SpringAnimation](https://doc.qt.io/qt-6/qml-qtquick-springanimation.html), [MultiEffect](https://doc.qt.io/qt-6/qml-qtquick-effects-multieffect.html) blur/shadow | not verified | partial: [offscreen Quick Test](https://doc.qt.io/qt-6/qtquicktest-index.html), `grabImage()` | partial: QML loads at runtime; [qmlpreview](https://doc.qt.io/qt-6/qtqml-tooling-qmlpreview.html) needs debugging enabled | LGPLv3 "forbids the creation of closed devices" ([page](https://www.qt.io/licensing/open-source-lgpl-obligations)); commercial devices pay distribution fees ([FAQ](https://www.qt.io/faq/qt-commercial-licensing)) except [Small Business](https://www.qt.io/development/qt-for-small-business) (€1090/yr) |
| LVGL 9.5 | yes: fbdev, DRM/KMS, Wayland, GLES ([README](https://github.com/lvgl/lvgl)) | partial: shadows, gradients, transforms; software blur new in [9.5](https://docs.lvgl.io/9.5/CHANGELOG.html); springs not found | CPU first, GPU accelerators; matching not verified | partial: [test module](https://docs.lvgl.io/9.5/debugging/test.html) with screenshot compare | no: runtime XML loader "not publicly available" ([Pro docs](https://lvgl.io/docs/pro/integration/loading-xml-files.mdx)) | core MIT; Pro editor/XML commercial ([pricing](https://lvgl.io/pro/pricing): $3,990/seat/yr or $20,000/product, no royalties) |
| Makepad | not verified | not verified | no CPU renderer found | not found | yes: live-editable DSL ([README](https://github.com/makepad/makepad)); on device not verified | MIT |
| iced 0.14 | not verified | partial: animation API ([releases](https://github.com/iced-rs/iced/releases)) | wgpu + tiny-skia; matching not verified | partial: headless and end-to-end tests | hot reload claimed; runtime files not found | MIT |
| egui 0.38 | not verified | no | no | partial: [kittest](https://github.com/emilk/egui/tree/main/crates/egui_kittest) snapshots | no | MIT OR Apache-2.0 |
| Xilem / Masonry | not verified ("experimental") | no | not verified | partial: [TestHarness](https://docs.rs/masonry_testing/latest/masonry_testing/) snapshots and time control | no | Apache-2.0 |
| Freya | not verified | partial | not verified | partial: headless tests ([README](https://github.com/marc2332/freya)) | no | MIT |
| GPUI | no embedded found | not verified | no | partial: `TestAppContext` | no | Apache-2.0 |
| Floem | not verified | partial: spring easing, keyframes ([README](https://github.com/lapce/floem)) | wgpu or Skia + tiny-skia fallback; matching not verified | not found | no | MIT |
| Blitz (Dioxus native) | not verified (beta) | not verified | not verified | not found | no | MIT OR Apache-2.0 ([README](https://github.com/DioxusLabs/blitz)) |
| TouchGFX | no: STM32 MCUs only | not verified | not verified | not verified | not verified | free on STM32 only ([ST release](https://www.st.com/content/st_com/en/about/media-center/press-item.html/p4101.html)) |
| Embedded Wizard | not verified | not verified | not verified | not verified | not verified | Studio €199/month/seat ([pricing](https://www.embedded-wizard.de/pricing)); royalties not found |
| Crank Storyboard | yes: Pi 3B ([support](https://support.cranksoftware.com/hc/en-us/articles/360045250612-Prototyping-With-Storyboard-on-Raspbian-Stretch-Raspberry-PI-3B)) | not verified | not verified | not verified | partial: engine loads `.gapp` at run time ([docs](https://docs.cranksoftware.com/docs/9.0/storyboard/exporting-and-running-on-your-embedded-target/running-storyboard-engine)) | per-unit royalty credits ([Schedule A](https://www.cranksoftware.com/storyboard/product-licensing-rla-schedule-a)) |
| Altia | not verified ([targets](https://www.altia.com/hardware-targets/): Linux, GLES) | not verified | not verified | not verified | not verified | not found |

### Result

No product meets all five points (STOP condition of this step not met).
- Slint is closest on (a) and (e), but its CPU and GPU outputs differ by design
  and commercial embedded use costs GPLv3 or a per-device royalty.
- Flutter has (b), but embedded Linux is community-supported and there is no CPU renderer.
- Qt has (a) and most of (b); devices need LGPL compliance (no closed devices)
  or distribution fees.
- LVGL has (a) under MIT; its runtime XML engine is not public.
- Nobody documents a machine-readable scene dump, layout lints, or matching
  GPU/CPU output. These are Glidepane's clearest gaps to fill (points c, d).
- Licence note: Glidepane (AGPL + commercial) is in the same model as Slint;
  the difference must come from (b)–(e).

## 2. Candidate crates

Versions, licences and release dates: crates.io API, read 2026-12-09
(`https://crates.io/api/v1/crates/<name>`); all in `results/2026-12-09-landscape.json`.
Limits: the crate's published source (README, CHANGELOG, src) at that version,
unless a URL is given. Nothing below was built or measured.

| Crate | Version (date) | Licence | Backend | Relevant facts and limits |
| --- | --- | --- | --- | --- |
| vello | 0.12.1 (2026-12-07) | Apache-2.0 OR MIT | wgpu, **needs compute shaders** + indirect dispatch (src/lib.rs) | Upstream README now calls it "experimental … for compute-capable GPUs" (moved under `research/`). Not on GLES 2.0/3.0 or WebGL2 (wgpu DownlevelFlags docs). Blur only as blurred rounded rect; general filters open (#476). No partial redraw API. Pi 4 needed a Mesa update and a CPU fallback (vello #653). |
| vello_cpu | 0.5.0 (2026-12-07) | Apache-2.0 OR MIT | CPU, SIMD for x86 and aarch64 (fearless_simd, NEON) | Path/rect clips, blend/opacity/mask/filter layers, Gaussian blur, drop shadow, inset shadows, linear/radial/sweep gradients. Limits: complex filter graphs panic; filters not in multithreaded mode; glyph caching experimental. No damage tracking (sub-rectangle render via offset only). No published Pi/Cortex-A numbers found. |
| vello_hybrid → **vello_gpu** | 0.2.0 (2026-08-07) → vello_gpu 0.5.0 (2026-12-07) | Apache-2.0 OR MIT | CPU strips + GPU raster, **no compute**; wgpu and browser WebGL2 | Renamed to vello_gpu. Mask layers, complex filters, some blend modes panic; wgpu backend "not yet fully optimized". Native GLES only through wgpu's best-effort GL (ES 3.0+); no native GLES/Pi testing found. |
| femtovg | 0.29.1 (2026-12-05) | MIT OR Apache-2.0 | OpenGL (glow) incl. **GLES 2.0** (`#version 100` path); optional wgpu | Clips, composite modes, Gaussian blur, backdrop blur (`blur_rect/blur_path`), filters, layers with opacity, masks, all gradient types, colour fonts. No CPU rasterizer, no custom shaders, no 3D transforms, no partial redraw API. Used by Slint's LinuxKMS backend on GLES 2.0 ([Slint docs](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_linuxkms/)). |
| tiny-skia | 0.12.0 (2026-02-02) | BSD-3-Clause | CPU, NEON without flags | "about 100-300% slower [than Skia] on ARM" (README). No text, no blur/filters, no global alpha, no layers. Two-year gap before 0.12.0. |
| parley | 0.14.0 (2026-12-02) | Apache-2.0 OR MIT | text layout (HarfRust shaping, fontique fallback) | Bidi, line breaking, justification, inline boxes, rich text builders, emoji, IME preedit in `PlainEditor`. Complex-script dictionary breaking behind a feature. AccessKit integration moved to an example in 0.12. Fontconfig on Linux (can be dlopen'ed). MSRV 1.96. |
| cosmic-text | 0.19.0 (2026-04-22) | MIT OR Apache-2.0 | HarfRust + swash raster + fontdb | Bidi, fallback, rich spans, colour emoji. IME preedit and AccessKit hooks not found. Slower release cadence (7.5 months since last). |
| taffy | 0.16.1 (2026-11-30) | MIT | layout | Block (with floats), Flexbox, CSS Grid. No inline/text layout (done outside), named grid tracks not implemented, no subgrid/table. |
| winit | 0.30.13 (2026-03-02); 0.31.0-beta.5 (2026-12-08) | Apache-2.0 | X11, Wayland | **No DRM/KMS** ([winit #1006](https://github.com/rust-windowing/winit/issues/1006), closed: out of tree). 0.31 beta adds `EventLoop::from_backend` for external backends. Kiosk alternatives: drm + gbm + EGL (as Slint LinuxKMS), softbuffer KMS backend, Smithay, or the [cage](https://github.com/cage-kiosk/cage) Wayland kiosk compositor. |
| accesskit (+ accesskit_unix) | 0.25.2 (2026-10-25); unix 0.24.2 (2026-12-06) | MIT OR Apache-2.0 | AT-SPI over D-Bus (zbus) | Active: text attributes, EditableText, Document, Image interfaces. Needs a D-Bus session on the device (inference, not checked). |
| wgpu | 31.0.1 (2026-12-05) | MIT OR Apache-2.0 | Vulkan first-class; GL "best effort (GL ES 3.0+)" | No GLES 2.0; no compute on GLES 3.0. Pi 5 Vulkan missing-triangle bug open ([#8740](https://github.com/gfx-rs/wgpu/issues/8740)); compute on Pi 4/5 wrong before Mesa 25 ([#1583](https://github.com/gfx-rs/wgpu/issues/1583)). |

Pi GPUs (Mesa docs): Pi 4/5 have a conformant GLES 3.1 driver and the V3DV
Vulkan driver ([v3d](https://docs.mesa3d.org/drivers/v3d.html)); Pi 0–3 are
GLES 2.0 only ([vc4](https://docs.mesa3d.org/drivers/vc4.html)).

### What this changes in the plan

1. **vello (compute) drops out as the device GPU renderer.** It cannot run on
   GLES boards and upstream calls it experimental. It stays only as an
   optional desktop path, if at all.
2. **GPU renderer candidates to measure: femtovg (GLES 2.0+, proven on
   KMS by Slint) and vello_gpu (no compute, but young and panics on masks).**
3. **CPU renderer: vello_cpu**, not tiny-skia (tiny-skia lacks text, blur,
   layers and global alpha). Damage tracking is ours to build (render
   sub-rectangles). Its arm64 speed is unmeasured: it must be measured.
4. **CPU and GPU from one family (vello_cpu + vello_gpu) shares one scene
   API**, which helps the "two renderers, one result" goal; femtovg would need
   its own adapter. 03 decides by measurement.
5. **Windowing:** winit for desktop; devices need our own DRM/KMS + GBM +
   EGL backend (or cage) — a Phase 1/3 item, not Phase 0.
6. **Text: parley** (IME, rich text, active), cosmic-text as fallback.
