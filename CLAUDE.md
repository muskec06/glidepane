# Glidepane — rules for Claude Code

Glidepane is a declarative GUI toolkit (AGPL-3.0-only or commercial licence) for embedded
Linux and desktop: a small UI language, a retained scene with animation, a
GPU and a CPU renderer with the same output, and headless verification
tooling. Details: dev/PROJECT.md (never read end to end).

## Measurement rule (most important)
- The cloud session has NO display, NO GPU and NO board. Every rendering path
  also runs headless and produces a PNG; correctness is checked by snapshot
  tests (`snapshots/`), not by looking. Open at most 3 PNGs per session.
- Every speed, size, memory or start-up claim needs a file in `results/`
  with the machine described. Compare against the Slint/Flutter baseline in
  `bench/` on the same machine, same run.
- Never claim a number or a visual result that was not measured: write
  "not measured". Device numbers come only from [DEVICE] steps the user runs.
- Phase 0–2 test on Linux only (cloud + GitHub Actions x86_64 and arm64).

## Core rules
- Reuse before writing: rendering, text, layout and windowing come from
  existing crates (PROJECT.md §6), each wrapped behind our own trait and
  pinned to an exact version.
- New dependency: permissive licence only (MIT, Apache-2.0, BSD, Zlib, ISC),
  never GPL/LGPL/AGPL: the owner sells commercial licences for the whole
  binary (PROJECT.md §12). Check std and existing dependencies first.
- Commits are authored as the owner (repository git config); no pull requests
  from outside are merged without the contributor agreement.
- UI files and themes are untrusted data: never execute them, no network, no
  files outside allowed folders.
- CPU and GPU renderers must pass the same snapshots (small tolerance).
- Each component and each animation has a snapshot test (animations: frames
  at fixed times with the deterministic clock).
- README states only what exists and was measured.
- Rust stable: `cargo fmt`, `clippy -D warnings`, `cargo test`.

## Commands
- Setup: `bash scripts/setup.sh` · Check: `bash scripts/check.sh`
- Baseline: `python3 bench/bench.py results/<date>-baseline.json /tmp/shots`
- Progress summary: `python3 scripts/progress.py`

## Session rules
### Read order (only these)
1. dev/STATUS.md  2. dev/DECISIONS.md  3. dev/steps/<phase>/<NN>-*.md
4. Code files named in the handoff note or that you will touch.
Do not read dev/PROJECT.md end to end (grep the section). Do not scan the repo.

### One step
- One session does ONE step; nothing listed under its "Out of scope".
- Too big: split into NNa/NNb, add both to STATUS, do only NNa.
- Unsure: take the most reasonable option, note it in the handoff; lasting
  choices also go to dev/DECISIONS.md.
- Stop and ask for: product, cost, licence, hardware or external-service
  decisions; [DEVICE] steps; phase gates.

### Token discipline
- Read by target (grep, line ranges); never re-read a file.
- Verify only with `bash scripts/check.sh` (log to /tmp, summary on screen).
- No lock files, vendored files in bulk, build output or binaries.
- Final message: Turkish, at most 10 lines: done, check status, commit, next.

### main stays green
- Push to main only when check.sh is clean. No pull requests.
- End of step: check → commit → push → STATUS updated in the same push.
- Unfinished: green → push, mark "partial"; red → push to `wip/<step>`,
  only STATUS changes on main. The handoff lists what remains.

### Handoff note (dev/STATUS.md, at most 8 lines)
```
### <step> — done|partial (<commit>)
- What exists: · Next step uses: · Run: · Measured: · Decision: · Open: · Remaining:
```
STATUS.md keeps the phase table, the LAST 3 notes and "Tried and dropped"
(max 5 lines); older notes move to dev/history/<phase>.md.

### DECISIONS.md
`D-NNN | date | step | decision | reason`; changed ones get "→ replaced by D-MMM".

### Phase gate
The last step of a phase runs `scripts/gate_phaseN.py`, writes the next
phase's step files from what was measured, and the user decides:
continue / change direction / stop.

### Reports
At every phase end and after every 4 steps: dev/reports/YYYY-MM-DD-<phase>-
<interim|final>.md, max 40 lines, Turkish.

### Language
Talk to the user in Turkish, briefly. The repository is English, except
dev/reports/.

## Current phase
Phase 3 — Devices. Steps: dev/steps/phase-3/ (scope D-042), gate dev/steps/phase-3/07-gate.md.
