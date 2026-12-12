# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01e-keyboard (dev/steps/phase-4/01e-keyboard.md); launch postponed for 01e-01g (D-057)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-4/01-scope.md) | done (D-050) | — |
| [01a-input-hardening](review-0.1.0.md) | done (review §A) | be27be0 |
| [01b-device-fixes](review-0.1.0.md) | done (review §B) | 61931a6 |
| [01c-runtime-fixes](review-0.1.0.md) | done (review §C) | 4ea9a28 |
| [01d-package-fixes](review-0.1.0.md) | done (review §D 1-3, 6-8, 11, 12) | 9c4ec4b |
| [01e-keyboard](steps/phase-4/01e-keyboard.md) | pending | — |
| [01f-charts-table](steps/phase-4/01f-charts-table.md) | pending | — |
| [01g-hmi-controls](steps/phase-4/01g-hmi-controls.md) | pending | — |
| [02-releases](steps/phase-4/02-releases.md) | pending | — |
| [03-install](steps/phase-4/03-install.md) | pending | — |
| [04-readme](steps/phase-4/04-readme.md) | pending | — |
| [05-docs](steps/phase-4/05-docs.md) | pending | — |
| [06-device-measure](steps/phase-4/06-device-measure.md) | pending [DEVICE] | — |
| [06b-public-repo](review-0.1.0.md) | pending: new public repo without dev/, CLAUDE.md, private data; clean history, the user as sole author (D-051) | — |
| [07-announce](steps/phase-4/07-announce.md) | pending | — |
| [08-gate](steps/phase-4/08-gate.md) | pending | — |

## Tried and dropped (max 5 lines)

## Handoff notes (last 3)

### 01d-package-fixes — done (9c4ec4b; CI fixes 626a596, 720f8a2)
- What exists: kit in crates/glidepane/kit/ (`KIT`, examples use `@kit/...`); 0.1.0, publishable crates with `include`, internal deps `=0.1.0`, caret versions; rust-version 1.96; .cargo/config.toml GLIDEPANE_SNAPSHOT_ROOT; main.rs `Fail::Usage` (exit 2) / `Fail::Run` (exit 1), `check_args`, `-V`; ci.yml msrv + package jobs; yocto gate 1.96 (master), PV 0.1.0+git
- Next step uses: `cargo package --locked --workspace --exclude render-spike` (all 5 crates build from their packages)
- Run: `cargo +1.96 check --locked --workspace --exclude render-spike --all-targets`
- Measured: x86_64 VM: workspace checks with Rust 1.96; packages 9-102 KB (.crate)
- Decision: D-053 (Rust 1.96, Yocto master; replaces D-046), D-054 (kit in crate), D-055 (no exact pins), D-056 (snapshot root)
- Open: wrynose not parsed in CI (scarthgap, whinlatter, master are; master needs LAYERNAME, no LAYERDEPENDS); glidepane-bin still without armv7 (§D 14)

### 01c-runtime-fixes — done (4ea9a28)
- What exists: wrapped text drawn with its lines, BreakWord for long words, `NodeKind::Text.lines` for bounds; `Ui.repaint` after reload; `show(None)` stops transitions (`Animator::stop`), drops focus/drag; scroll re-clamp in `layout_pass`, `HOLD_MS` no-fling; `Ui::at(now)` (kms.rs calls it); `Spring::sane` + NaN/gap guards; checker: spring ranges, no `animate` on in/out, base-element events on components; `Fonts::carets` + grapheme `Edit::with_stops`; blur spread in `Prep::commands`; `Loader::load_seen` + `Watch::touch(tried)`
- Next step uses: nothing new
- Run: `cargo test -p glidepane --test runtime`
- Measured: x86_64 VM: release binary 5,317,376 B (+44 KB); click in a 2000-char field: not measured in release (debug test: 3 clicks < 1 s)
- Decision: none lasting
- Open: idle KMS loop still wakes every 16 ms (01b)

### 01b-device-fixes — done (61931a6)
- What exists: input.rs (Decoder: SYN_DROPPED resync, per-slot positions `slots`/`shown`, `with_slot`, `gone`; Devices: INPUT_PROP_DIRECT for scanned touch, ENODEV drop, logged grab/EACCES/no devices, `fds`); kms.rs (`Format` Xrgb8888/Xbgr8888/Rgb565 with `blit`/`grab`, `pick_format` from plane formats, `Planar` + add_planar_framebuffer, `Restore` guard, `catch_signals` sigaction no SA_RESTART + SIGHUP/SIGQUIT, `say` ignores EPIPE, poll-based vblank wait with 1 s timeout, page-flip fallback, Ctrl+C stops, --mode over all connectors, free CRTC preferred); touch_test.py Ctrl+C check
- Next step uses: nothing new
- Run: `sudo python3 scripts/touch_test.py` (vkms + uinput)
- Measured: CI kms run (x86_64/arm64): all kms/touch checks ok; Ctrl+C stops in 0.05/0.07 s; kit interval p99 16.85/17.05 ms
- Open: idle loop still wakes every 16 ms (needs a next-deadline API in Ui); RGB565/XBGR8888 paths tested only headlessly (vkms offers XRGB8888)
