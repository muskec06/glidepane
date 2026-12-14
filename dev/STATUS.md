# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/02-releases (dev/steps/phase-4/02-releases.md); 01j-01o done (D-060); TI-style examples after the release (D-062)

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
| [01m-app-charger](steps/phase-4/01m-app-charger.md) | done | 622f605 |
| [01n-app-thermostat](steps/phase-4/01n-app-thermostat.md) | done | 9b31144 |
| [01o-app-intercom](steps/phase-4/01o-app-intercom.md) | done | 231890b |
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

### 01o-app-intercom — done (231890b)
- What exists: examples/apps/intercom/intercom.gp (1024x600; pages Door/Home/Log; `image "@door"`; call idle/ringing/talking; room edits as `edit` + event); examples/apps/intercom.rs (`Intercom`: door station, 320x180 camera frames at 10 fps via `Ui::set_image`, rooms, scenes, log); tests/app_intercom.rs (4 tests, 6 snapshots); interim report 4
- Next step uses: all five apps run with `apps NAME` (pump, kiosk, charger, thermostat, intercom); docs/guide/examples.md lists them
- Run: `cargo run -p glidepane --example apps -- intercom`
- Measured: 175 tests; the window ran 5 s under Xvfb without errors; camera frame cost not measured
- Open: the five app screens not looked at (image budget); kit lacks a large dial and zero-padded number format

### 01n-app-thermostat — done (9b31144)
- What exists: examples/apps/thermostat/thermostat.gp (`size: fill`, Home/Schedule pages, dial from `arc` paths, `out target/mode/day/period`, edits sent as `edit_time`/`edit_temp` + event); examples/apps/thermostat.rs (`Thermostat`: room, week clock at 60x, schedule [[f64; 8]; 7], hold to the next period); apps runner `--display WxH`; tests/app_thermostat.rs (4 tests, 6 snapshots incl. 1280x800)
- Next step uses: the same pattern; `repeat` over a literal list (a list-valued prop counts as unbounded in the expansion limit)
- Run: `cargo run -p glidepane --example apps -- thermostat --display 1280x800`
- Measured: 171 tests; the window ran 4 s under Xvfb without errors
- Open: no large dial in the kit; time text "hh:mm" is built with conditionals (no zero-padded format); screens not looked at (image budget)

### 01m-app-charger — done (622f605)
- What exists: examples/apps/charger/charger.gp (480x800, `in state` idle/plugged/charging/done/fault, charge ring from two `arc` paths, `out limit`); examples/apps/charger.rs (`Charger`: 60x simulated car and power module, `plug`, `fault` field for tests); "charger" in examples/apps/main.rs; tests/app_charger.rs (4 tests, 6 snapshots)
- Next step uses: the same pattern; the app owns the state and the screen only sends events
- Run: `cargo run -p glidepane --example apps -- charger --png /tmp/c.png --at 20000`
- Measured: 167 tests; the charger window ran 4 s under Xvfb without errors
- Open: no fault can be raised from the running demo (tests only); a large ring gauge is not in the kit (Gauge is 160 px with warn colours); screens not looked at (image budget)
