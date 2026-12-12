# Status

**Phase:** 4 — Launch (Phase 3 gate passed; user chose to continue, D-049; Phase 3 table in dev/history/phase-1.md)
**Next step:** phase-4/01g-hmi-controls (dev/steps/phase-4/01g-hmi-controls.md); launch postponed for 01e-01g (D-057)

| Step | State | Commit |
| --- | --- | --- |
| [01-scope](steps/phase-4/01-scope.md) | done (D-050) | — |
| [01a-input-hardening](review-0.1.0.md) | done (review §A) | be27be0 |
| [01b-device-fixes](review-0.1.0.md) | done (review §B) | 61931a6 |
| [01c-runtime-fixes](review-0.1.0.md) | done (review §C) | 4ea9a28 |
| [01d-package-fixes](review-0.1.0.md) | done (review §D 1-3, 6-8, 11, 12) | 9c4ec4b |
| [01e-keyboard](steps/phase-4/01e-keyboard.md) | done | f18565c |
| [01f-charts-table](steps/phase-4/01f-charts-table.md) | done | ff4999a |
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

### 01f-charts-table — done (ff4999a)
- What exists: value.rs `plot(values, w, h, lo, hi)` (plot/plot_area 3..5 args, non-finite values left out); kit/display.gp `TrendChart` (4 series, 5 y labels, 7 x labels, legend, 4 limits) and `Table` (8 columns, 100 rows via literal `repeat` + `if`, x1..x7 props, scroll, `select`); examples/guide/kit-data.gp; tests/data.rs (3); ci.yml package job drops ~/.cargo/registry/src/*/glidepane* (929040c)
- Next step uses: literal `repeat N` + `if i < len(list)` for lists from the app (nested repeats over app lists exceed the 20000 load limit)
- Run: `cargo test -p glidepane --test data`
- Measured: x86_64 VM: release binary 5,323,008 B (+6 KB); 139 tests
- Decision: none lasting
- Open: Table rows not focusable (no arrow keys); local `cargo package` needs `cargo clean -p glidepane-lang ...` after a language change (stale registry build)

### 01e-keyboard — done (f18565c)
- What exists: `Stmt::Key` (`key expr`; parser keeps `key = ..`), `keep_focus` (schema COMMON, `Target.keep_focus`, `Ui::keeps_focus`), `Ui::send_key` (key() = send_key + dispatch), `Ui.typed` delivered first in `dispatch` (keys sent during delivery dropped); kit/input.gp `KeyCap`, `Keypad`, `Keyboard` (en, tr, shift, 123 page); examples/guide/kit-keyboard.gp; tests/keyboard.rs (3); schema_json `statements`
- Next step uses: `KeyCap`-style components built from kit tokens; `at(ui, label, nth)` in tests/keyboard.rs finds elements by text from the dump
- Run: `cargo test -p glidepane --test keyboard`
- Measured: x86_64 VM: release binary 5,316,960 B (no change worth noting); 136 tests
- Decision: D-057 (launch postponed for 01e-01g)
- Open: key repeat on hold, auto-show while a field is focused (screens use `if`)

### 01d-package-fixes — done (9c4ec4b; CI fixes 626a596, 720f8a2)
- What exists: kit in crates/glidepane/kit/ (`KIT`, examples use `@kit/...`); 0.1.0, publishable crates with `include`, internal deps `=0.1.0`, caret versions; rust-version 1.96; .cargo/config.toml GLIDEPANE_SNAPSHOT_ROOT; main.rs `Fail::Usage` (exit 2) / `Fail::Run` (exit 1), `check_args`, `-V`; ci.yml msrv + package jobs; yocto gate 1.96 (master), PV 0.1.0+git
- Next step uses: `cargo package --locked --workspace --exclude render-spike` (all 5 crates build from their packages)
- Run: `cargo +1.96 check --locked --workspace --exclude render-spike --all-targets`
- Measured: x86_64 VM: workspace checks with Rust 1.96; packages 9-102 KB (.crate)
- Decision: D-053 (Rust 1.96, Yocto master; replaces D-046), D-054 (kit in crate), D-055 (no exact pins), D-056 (snapshot root)
- Open: wrynose not parsed in CI (scarthgap, whinlatter, master are; master needs LAYERNAME, no LAYERDEPENDS); glidepane-bin still without armv7 (§D 14)
