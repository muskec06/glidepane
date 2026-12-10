# 05 — Hot reload

**Goal:** Edit a `.gp` file and see the change in the running window without
losing app state.

**Read:** crates/glidepane-lang/src/loader.rs, crates/glidepane/src/ui/mod.rs.

**Do**
- Watch the loaded files (std only if it is enough, else a small permissive
  crate); on change re-check, rebuild the UI, keep `in`/`out` values and the
  current screen; on error keep the old UI and print the diagnostic.
- Measured: reload time for the dashboard and the kit gallery (results/).
- Test: headless reload keeps values; a broken file keeps the old UI.

**Done when:** check clean; reload time measured.
**Out of scope:** reloading Rust code.
