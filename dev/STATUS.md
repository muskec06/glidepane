# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01i-image-surface (dev/steps/phase-4/01i-image-surface.md); launch postponed for 01e-01i (D-057, D-058)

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
| [01i-image-surface](steps/phase-4/01i-image-surface.md) | pending | — |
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

### 01h-scaling — done (de660c1)
- What exists: `Scene::set_root`; `Ui::size/scale/set_scale/fills/set_display` (logical size; `size: fill`); session `load` takes `display`, `scale`; CLI `--display WxH`, `render --scale K`, `run --scale auto|fit|K` (`kms::Scale`, `kms::choose_scale`, `kms::turned`); examples/guide/fill.gp; tests/scaling.rs (3); kms_test.py: turned screen shrunk, fill screen on vkms
- Next step uses: `ui.size()` (screen units) vs `ui.scene().width` (pixels); pointer input in screen units
- Run: `cargo test -p glidepane --test scaling`
- Measured: x86_64 VM: release binary 5,357,072 B; 147 tests; at scale 2 < 1 % of pixels differ from the 1x picture (2x2 average, tol 40)
- Open: vkms checks run only in CI (kms.yml); no display on this VM

### 01g-hmi-controls — done (3e3fde2)
- What exists: kit/input.gp `StepButton`, `Stepper` (keys, Home/End), `TimePicker` (minutes since midnight), `DatePicker` (yyyymmdd; dim/leap props), `SideNav` (12 items, focusable rows); kit/display.gp `Spinner` (`rotate: loop(900ms) * 360deg`), `StatusLamp`, `AlarmBanner` (overlay), `AlarmList` (50 rows); examples/guide/kit-hmi.gp; tests/hmi.rs (5); kit 32 components
- Next step uses: nothing new; README and docs list the kit (04/05 rewrite them)
- Run: `cargo test -p glidepane --test hmi`
- Measured: x86_64 VM: release binary 5,334,656 B (+12 KB); 144 tests
- Decision: none lasting
- Open: no picture of the kit-hmi/kit-data screens was looked at (image budget); layout checked from the scene dump and pixel probes only

### 01f-charts-table — done (ff4999a)
- What exists: value.rs `plot(values, w, h, lo, hi)` (plot/plot_area 3..5 args, non-finite values left out); kit/display.gp `TrendChart` (4 series, 5 y labels, 7 x labels, legend, 4 limits) and `Table` (8 columns, 100 rows via literal `repeat` + `if`, x1..x7 props, scroll, `select`); examples/guide/kit-data.gp; tests/data.rs (3); ci.yml package job drops ~/.cargo/registry/src/*/glidepane* (929040c)
- Next step uses: literal `repeat N` + `if i < len(list)` for lists from the app (nested repeats over app lists exceed the 20000 load limit)
- Run: `cargo test -p glidepane --test data`
- Measured: x86_64 VM: release binary 5,323,008 B (+6 KB); 139 tests
- Decision: none lasting
- Open: Table rows not focusable (no arrow keys); local `cargo package` needs `cargo clean -p glidepane-lang ...` after a language change (stale registry build)

