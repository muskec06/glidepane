# Promo videos — sources

Five 1080p/30 fps promo videos rendered from HTML scenes (a small deterministic timeline engine), with an
offline Piper voice-over and a generated music bed. Every screen in them is drawn by Glidepane itself: the
`frames` tool loads a `.gp` file, plays scripted input (set, click, drag, theme, key) and writes each frame
at 2× scale. Numbers come from `results/` and the README's "Measured" table; anything not measured says so
on screen.

| Video | Script | Length |
|---|---|---|
| `v1_overview` — what Glidepane is, measured comparison, proposed business model (investors) | `src/v1_overview.json` | ~111 s |
| `v2_language` — the screen language, kit, themes, motion, hot reload, lints | `src/v2_language.json` | ~84 s |
| `v3_board` — on the device: DRM/KMS, size, first frame, load, input, Yocto | `src/v3_board.json` | ~82 s |
| `v4_agents` — the MCP server: an agent loads, lints, fixes and drives a screen | `src/v4_agents.json` | ~68 s |
| `v5_apps` — the five example apps (pump, kiosk, charger, thermostat, intercom) running with their app side | `src/v5_apps.json` | ~117 s |

The business model in v1 is a proposal (AGPL + a commercial licence per product, no per-device royalties);
change `s_business` in `src/v1_overview.html` when it is decided. No prices are shown.

The rendered MP4s and frames are not committed (size); rebuild them as below.

## Rebuild

Needs ffmpeg, Node with Playwright (Chromium), `pip install piper-tts` and the voice `en_US-ryan-high.onnx`
(+ `.json`, from rhasspy/piper-voices) in `video/../tts/`. Fonts: Inter, Inter Display, JetBrains Mono.

```bash
# 1. frames: every shot in shots.json -> video/assets/<name>/NNNN.png (run from the repository root)
cargo build --release --manifest-path docs/media/promo/frames/Cargo.toml
docs/media/promo/frames/target/release/promo-frames docs/media/promo/shots.json docs/media/promo/video/assets
# v5: the example apps run behind their screens ("app" in shots_v5.json); taps are found by text
docs/media/promo/frames/target/release/promo-frames docs/media/promo/shots_v5.json docs/media/promo/video/assets
# 2. work folder
cd docs/media/promo && mkdir -p video/out && cp -r src video/ && cp tools/* video/ && cd video
python3 -m http.server 8800 --bind 127.0.0.1 &
# 3. per video: voice + music, layout check, frames, mux
python3 build_audio.py v1_overview
node check.js v1_overview
node render.js v1_overview 30
bash mux.sh v1_overview          # -> out/v1_overview/v1_overview.mp4
```

`node preview.js <name> <t>...` writes stills. `PROMO_DRY=1 promo-frames shots_v5.json /tmp/x` plays the
shots without drawing and prints each shot's `print` values (to check that the taps did what they should). The MCP log shown in v4 comes from
`python3 demo/mcp_run.py <dir> <glidepane binary>` (a real session: load, lint, fix, click, get,
screenshot); the agent's own text in v4 is illustrative.
