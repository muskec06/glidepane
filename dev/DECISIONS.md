# Decisions

`D-NNN | date | step | decision | reason`

| D-001 | 2026-12-09 | start | Build a toolkit (Glidepane) first, the HMI kit (formerly Kadran) on top of it later | user decision; Slint's free licence excludes embedded, Flutter is heavy (baseline results) |
| D-002 | 2026-12-09 | start | Phases 0–2 are tested on Linux only (cloud + GitHub Actions) | user decision, speed |
| D-003 | 2026-12-09 | start | Reuse existing crates for rendering, text, layout, windowing; wrap and pin them | size of the work (PROJECT.md §6) |
| D-004 | 2026-12-09 | start | Licence: AGPL-3.0-only, plus a commercial licence and support sold by the copyright holder (Mustafa Keceli); dependencies permissive only; outside contributions need a contributor agreement | user decision: keep the right to sell licences and support (PROJECT.md §12) |
