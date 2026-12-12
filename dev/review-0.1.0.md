# Pre-release review for 0.1.0 (2026-12-11)

Four independent reviews (security, device code, core correctness, release
readiness). Items marked (R) were reproduced; others were read in the code.
Fix steps: phase-4/01a–01d in dev/STATUS.md. Scratch reproductions are not kept.

## A. Hostile input (.gp files, MCP) — step 01a: all fixed, crates/glidepane/tests/hostile.rs
1. (R) Exponential string growth: `p1 = p0 + p0` chains → OOM abort. ui/value.rs:304. Cap string results at MAX_STRING.
2. (R) Runtime repeat expansion: nested `repeat` over non-literal counts / lists (32 slots each) → OOM. ui/mod.rs:766, loader.rs:583. Running element count at build; count non-literal repeats as max.
3. (R) `self.count += mult` wraps after saturation → limit bypassed. loader.rs:491. `saturating_add`.
4. (R) Component parameters re-evaluated on every read → exponential time (hang). ui/value.rs:345. Evaluate once into signals.
5. (R) Component cycle check walks every path → exponential (hang). loader.rs:426. DFS with visited set.
6. (R) `clamp` with NaN bounds panics; `inf` literals allowed. ui/value.rs:414, lexer.rs:111. Reject non-finite literals; NaN-safe clamp.
7. (R) Huge `arc` sweep/radius → OOM. ui/value.rs:363/434. Clamp sweep to ±360°, radius bound.
8. (R) No screen size limit → `render`/`screenshot` OOM. ui/mod.rs:587. Load error above 16 MP or non-finite.
9. (R) Invalid UTF-8 line or any panic ends the MCP server. mcp.rs:83. Per-line -32700; catch_unwind → -32603.
10. Unbounded MCP line length. mcp.rs:82. Byte cap with read_until.
11. File-existence oracle via different errors outside allowed folders. session.rs:155, loader.rs. Same error for both.
12. FIFO in an allowed folder hangs the loader. loader.rs read(). Require is_file, read through take().
13. Grid `cell: 65535` overflows i16 (debug panic). layout/lib.rs:374. Saturate and cap.

## B. DRM/KMS and evdev — step 01b: fixed 1-10, 12, 13 (61931a6); 11 partly (idle waits on input fds, still wakes every 16 ms: the Ui has no next-deadline API)
1. `SYN_DROPPED` ignored → stuck touch/modifier on slow boards. input.rs:101-143. Drop to SYN_REPORT, reset state.
2. `println!` + `panic = "abort"`: closed stdout aborts without restoring the CRTC. kms.rs:348/420. writeln! and ignore EPIPE.
3. Touchpads/tablets taken as touch screens and grabbed. input.rs:332. Require INPUT_PROP_DIRECT.
4. Keyboard grabbed on the local console → no Ctrl+C. input.rs:345. Ctrl+C stops; `--no-grab`.
5. `signal()` sets SA_RESTART: a missing flip event hangs, SIGTERM ignored. kms.rs:265/424. poll() the DRM fd with a timeout.
6. No pixel-format check (tilcdc/BeagleBone may lack XRGB8888). kms.rs:258. Check plane formats; XBGR8888/RGB565 blit or clear error.
7. Unsupported page flip is fatal. kms.rs:422. Fall back to set_crtc.
8. MT slot assumed 0 at open; one `pos` shared by all slots. input.rs:83/113. Read ABS_MT_SLOT; per-slot positions.
9. Unplugged device read forever, pointer stays down. input.rs:366. Drop on ENODEV, emit Leave.
10. Restore when the CRTC was inactive passes connectors without mode (EINVAL); no SIGHUP/SIGQUIT. kms.rs:253/285.
11. Idle loop wakes 60×/s. kms.rs:391. poll() input fds; timer only while animating.
12. `--mode` searches only the first connector; fallback CRTC may be in use (dual HDMI). kms.rs:176-207.
13. Silent input failures (grab result, EACCES, dropped `--input`). input.rs:318-345. Log them.

## C. Runtime correctness — step 01c: all fixed (4ea9a28), crates/glidepane/tests/runtime.rs
1. (R) `wrap: true` / `lines: N` ignored when drawing: text is one line with ellipsis. ui/mod.rs:1390 (`fit(.., 1)`), 1384.
2. (R) Hot reload discards the new scene's full damage → stale pixels on KMS. ui/reload.rs:133.
3. (R) `show(.., None)` does not cancel a running transition → wrong screen visible. ui/mod.rs:645.
4. (R) A long word overflows its box outside damage bounds → partly erased. text.rs:92, prep.rs:125.
5. (R) Scroll offset not re-clamped when content shrinks. ui/mod.rs:1486.
6. (R) Release after holding still flings with old velocity. ui/mod.rs:1777.
7. (R) Large spring damping/stiffness → NaN forever, constant damage. anim.rs:92, check.rs:375.
8. (R) `animate` on `in`/`out` accepted by the checker, ignored at runtime. check.rs:181.
9. (R) Click/drag in a long field is O(n²) shaping (306 ms at 2040 chars). field.rs:121.
10. (R) Partial redraw culls children of a blurred group → halo erased. prep.rs:125.
11. Reload misses a fix to a newly added `use` file after a failed reload. reload.rs:41/93.
12. `on change` rejected on components based on `scroll`/`field`. check.rs:199.
13. Field editing by chars, not graphemes; multi-codepoint input dropped. field.rs:77.
14. `show()` keeps focus and scroll drag of the old screen. ui/mod.rs:636.
15. Input events use the last frame's time (on-demand hosts). ui/mod.rs:1105.

## D. Release readiness — step 01d: fixed 1-3, 6-8, 11, 12 (9c4ec4b); 4, 5, 9, 10, 14, 15 in steps 02-05; 13 in 06b
1. (R) `@kit` is `include_str!` from outside the crate → `cargo package -p glidepane` fails. ui/mod.rs:2320. Move kit files into the crate.
2. (R) Path dependencies without `version`; workspace `version = "0.0.0"`, `publish = false`. Cargo.toml.
3. (R) parley/fontique 0.14 need Rust 1.96: `rust-version = "1.85"` is wrong and the Yocto source recipe cannot build on whinlatter (1.90); D-046 premise wrong. Set 1.96, recipe gate 1.96 (oe-core master only), MSRV job in CI.
4. No tag-triggered release, no versioned names, no SHA256SUMS, no .deb. release.yml (step 02/03).
5. No third-party licence notices in archives/.deb; Yocto LICENSE lists only AGPL. cargo-about.
6. Crate metadata thin; packages ship tests reading ../../examples; `include` missing.
7. Public snapshot API writes under CARGO_MANIFEST_DIR/../.. render/snapshot.rs:84.
8. Exact `=` pins in library crates.
9. Stale docs: README "Phase 2, not released", ui-language-v0 "nothing parsed yet", phase/D-numbers; no contact (step 04/05).
10. README "hot reload in a window" exists only as a source example; 20 vs 21 kit files; mcp.md 4.9 MB.
11. CLI: runtime errors exit 2 with usage; unknown flags accepted; no-args message; no `-V`.
12. CI: bench/render on every push; yocto.yml runs on tags with default permissions; no `cargo package`/MSRV job.
13. Public repo contains CLAUDE.md, dev/ (pricing in PROJECT.md §12, Turkish reports), session links in commits — user decision.
14. Yocto: glidepane-bin lacks armv7; source recipe tracks `main`; layer needs its own LICENSE.
15. No CHANGELOG.md, SECURITY.md.
