# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01b-device-fixes (dev/review-0.1.0.md §B)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-4/01-scope.md) | done (D-050) | — |
| [01a-input-hardening](review-0.1.0.md) | done (review §A) | be27be0 |
| [01b-device-fixes](review-0.1.0.md) | pending (review §B) | — |
| [01c-runtime-fixes](review-0.1.0.md) | pending (review §C) | — |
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

### 01a-input-hardening — done (be27be0)
- What exists: limits for hostile .gp/MCP input: runtime element budget + screen size limit (ui/mod.rs `budget`, `check_built`, MAX_BUILT/MAX_SIDE/MAX_PIXELS); string cap (value.rs `capped`); memoized params/defaults (value.rs `memo`); linear cycle check + depth guard (loader.rs `cycle`, `Expander::fill`); non-literal repeats counted as 1000 (`RUNTIME_REPEAT`); finite literals (lexer); NaN-safe clamp, bounded arc; MCP: byte-capped lines, non-UTF-8 and panics answered (mcp.rs `serve`); same error for missing/outside paths (`loader::lexical`); regular files only, read through take(); grid cell cap
- Next step uses: crates/glidepane/tests/hostile.rs pattern (run the binary, exit 0/1 within a time limit)
- Run: `cargo test --release -q -p glidepane --test hostile`
- Measured: x86_64 VM: every review case refused or drawn in < 0.1 s; panic=unwind binary 5,273,376 B vs 5,021,232 B (+5 %); gallery render 24.5 ms median of 5 (was ~22)
- Decision: D-052 (release profile panic = "unwind")

### 07-gate — done, gate passed (dc77f96; CI fix 8d355ae)
- What exists: scripts/gate_phase3.py (run in kms.yml on vkms + uinput); dev/steps/phase-4/ (draft, 8 steps); scripts/device_bench.py; armv7 release job (17e7e7f)
- Next step uses: the user's decision; then phase-4/01-scope
- Run: `python3 scripts/gate_phase3.py --out gate.json` (needs sudo, /dev/dri, /dev/uinput)
- Measured: CI run 48805550550 x86_64/arm64: all 5 gate rows met; binary 5.0/3.9 MB; first KMS frame from process start 16.0/15.8 ms; kit interval p99 16.70/17.30 ms; dashboard render median 0.19/0.24 ms (results/2026-12-11-gate-phase3-ci.json). Boards: not measured
- Decision: D-047 (armv7 archive), D-048 (board numbers deferred to phase-4/06)
- Open: real boards, full Yocto image build, touch latency

### 05-yocto — done (e22975b; CI fixes 9cb0262, 56278d6)
- What exists: yocto/meta-glidepane (glidepane_git.bb cargo class, skipped below Rust 1.85; glidepane-bin from GLIDEPANE_ARCHIVE, RPROVIDES glidepane; fonts-inter_4.1.bb; glidepane-demo: app.gp + glidepane-app.service); scripts/yocto_crates.py (writes glidepane-crates.inc, --check, --srcrev); .github/workflows/yocto.yml
- Next step uses: `IMAGE_INSTALL:append = " glidepane-demo"` on the user's board image; the release tarball for glidepane-bin
- Run: `python3 scripts/yocto_crates.py --check`
- Measured: CI run 48789680826: scarthgap parse ok (glidepane skipped, demo graph resolves via glidepane-bin); whinlatter parse + `-c fetch` of git, 394 crates and Inter ok, demo graph 1181 tasks resolves. Image build: not measured
- Decision: D-046
- Open: no full bitbake build (too big for a hosted runner) -> step 06 on the user's build machine; SRCREV must be bumped by hand (yocto_crates.py --srcrev)
