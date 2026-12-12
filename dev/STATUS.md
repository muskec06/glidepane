# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01d-package-fixes (dev/review-0.1.0.md §D 1-3, 6-8, 11, 12)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-4/01-scope.md) | done (D-050) | — |
| [01a-input-hardening](review-0.1.0.md) | done (review §A) | be27be0 |
| [01b-device-fixes](review-0.1.0.md) | done (review §B) | 61931a6 |
| [01c-runtime-fixes](review-0.1.0.md) | done (review §C) | 4ea9a28 |
| [01d-package-fixes](review-0.1.0.md) | pending (review §D 1-3, 6-8, 11, 12) | — |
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

### 01a-input-hardening — done (be27be0)
- What exists: limits for hostile .gp/MCP input: runtime element budget + screen size limit (ui/mod.rs `budget`, `check_built`, MAX_BUILT/MAX_SIDE/MAX_PIXELS); string cap (value.rs `capped`); memoized params/defaults (value.rs `memo`); linear cycle check + depth guard (loader.rs `cycle`, `Expander::fill`); non-literal repeats counted as 1000 (`RUNTIME_REPEAT`); finite literals (lexer); NaN-safe clamp, bounded arc; MCP: byte-capped lines, non-UTF-8 and panics answered (mcp.rs `serve`); same error for missing/outside paths (`loader::lexical`); regular files only, read through take(); grid cell cap
- Next step uses: crates/glidepane/tests/hostile.rs pattern (run the binary, exit 0/1 within a time limit)
- Run: `cargo test --release -q -p glidepane --test hostile`
- Measured: x86_64 VM: every review case refused or drawn in < 0.1 s; panic=unwind binary 5,273,376 B vs 5,021,232 B (+5 %); gallery render 24.5 ms median of 5 (was ~22)
- Decision: D-052 (release profile panic = "unwind")
