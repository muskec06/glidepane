# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01m-app-charger (dev/steps/phase-4/01m-app-charger.md); launch postponed for 01j-01o (D-060)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-4/01-scope.md) | done (D-050) | — |
| [01a-input-hardening](review-0.1.0.md) | done (review §A) | be27be0 |
| [01b-device-fixes](review-0.1.0.md) | done (review §B) | 61931a6 |
| [01c-runtime-fixes](review-0.1.0.md) | done (review §C) | 4ea9a28 |
| [01d-package-fixes](review-0.1.0.md) | done (review §D 1-3, 6-8, 11, 12) | 9c4ec4b |
| [01e-keyboard](steps/phase-4/01e-keyboard.md) | done | f18565c |
| [01f-charts-table](steps/phase-4/01f-charts-table.md) | done | ff4999a |
| [01g-hmi-controls](steps/phase-4/01g-hmi-controls.md) | done | 3e3fde2 |
| [01h-scaling](steps/phase-4/01h-scaling.md) | done | de660c1 |
| [01i-image-surface](steps/phase-4/01i-image-surface.md) | done | e4d967d |
| [01j-buttons-icons](steps/phase-4/01j-buttons-icons.md) | done | 42fce72 |
| [01k-app-pump](steps/phase-4/01k-app-pump.md) | done | 6372d83 |
| [01l-app-kiosk](steps/phase-4/01l-app-kiosk.md) | done | 1718fbe |
| [01m-app-charger](steps/phase-4/01m-app-charger.md) | pending | — |
| [01n-app-thermostat](steps/phase-4/01n-app-thermostat.md) | pending | — |
| [01o-app-intercom](steps/phase-4/01o-app-intercom.md) | pending | — |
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

### 01l-app-kiosk — done (1718fbe)
- What exists: examples/apps/kiosk/kiosk.gp (1024x600, `out page` menu/detail/brewing/done/error, drink JPEGs drawn for the example); examples/apps/kiosk.rs (`Kiosk`: stock, water tank, brew; `setup_shared`); "kiosk" in examples/apps/main.rs; tests/app_kiosk.rs (4 tests, 6 snapshots)
- Next step uses: the same pattern; idle timeouts by comparing the screen's `out` values each tick (`Kiosk::choices`)
- Run: `cargo run -p glidepane --example apps -- kiosk --png /tmp/k.png --at 2000`
- Measured: 163 tests; the kiosk window ran 5 s under Xvfb without errors
- Open: kiosk screens not looked at (image budget); pixel probes show the pictures drawn

### 01k-app-pump — done (6372d83)
- What exists: `Ui::every(ms, f)` (ui/mod.rs `run_timers` in `frame`, moved over reloads); examples/apps/pump/pump.gp; crates/glidepane/examples/apps/ (main.rs: runner `apps NAME [--png OUT --at MS | --kms]`, window.rs: winit + softbuffer, pump.rs: simulation with `setup`/`setup_shared`); tests/app_pump.rs (`App` helper: run, find by text, tap, hold); docs/guide/examples.md
- Next step uses: add `mod kiosk;` and a match arm in examples/apps/main.rs `app()`; copy the `App` test helper; event values reach the app through `out` values set by the screen before `emit`
- Run: `cargo run -p glidepane --example apps -- pump` (window) or `cargo test -p glidepane --test app_pump`
- Measured: x86_64 VM: 159 tests; release binary 5,599,152 B (library change only); window ran 6 s under Xvfb without errors
- Decision: example app logic only through `Ui::on` + `Ui::every`, so every runner and the tests share it
- Open: `Ui::on` callbacks get no event value (read an `out` instead); the pump screen not looked at (image budget)

### 01j-buttons-icons — done (42fce72)
- What exists: crates/glidepane-lang/src/icons.rs (`ICONS`, `icon(name)`; 89 Lucide icons, LICENSE-lucide; scripts/lucide_icons.py regenerates, fixes leading relative `m`); `icon("name")` function with load-time name check; kit `Icon { name }`, `Button` (`icon`, `large`, kind "danger"), `HoldButton` (`time`, `confirm`), `Segmented` (`items`, `icons`, `select`), `TileButton`; `on hold` + `hold:` (ui/mod.rs `hold_check` in `frame`); `animate p: <duration param>`
- Next step uses: examples/guide/kit-buttons.gp as the reference for app screens; tests/buttons.rs shows how to drive a hold (pointer down, frames, release)
- Run: `cargo test -p glidepane --test buttons`
- Measured: x86_64 VM: release binary 5,598,128 B (+27,392 B); 155 tests
- Decision: Button size is `large: bool` (a `size` parameter would clash with the element's `size`); kind "danger" added
- Open: HoldButton cannot be held from the keyboard (Enter clicks); new screens not looked at (image budget)

