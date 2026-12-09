# Glidepane

A declarative GUI toolkit for embedded Linux and desktop — **planned; nothing
usable exists yet.** The goal: a small UI language, a retained scene with a
real animation system, a GPU renderer and a fast CPU renderer that produce the
same pixels, and tooling that lets a person or an AI agent build and verify a
screen without a display.

State: Phase 0 (proof). What exists today is the project plan
([dev/PROJECT.md](dev/PROJECT.md)), the progress table
([dev/STATUS.md](dev/STATUS.md)) and a measured baseline: the same dashboard
written in Slint and Flutter ([bench/](bench/),
[results](results/2026-12-08-baseline-slint-flutter.json)).

| The baseline screen in Slint | The same screen in Flutter |
| --- | --- |
| ![Slint](docs/images/spike-slint.png) | ![Flutter](docs/images/spike-flutter.png) |

## Licence

Copyright (c) 2026 Mustafa Keceli.

Glidepane is licensed under the GNU Affero General Public License v3.0 only
([LICENSE](LICENSE)). A commercial licence for closed-source products is
planned; contact the author. Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md).
