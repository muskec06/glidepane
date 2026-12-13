# Phase 4 — Launch (draft, written at the Phase 3 gate)

Starting point (measured, Phase 3): `glidepane run` draws straight to a
DRM/KMS display with touch and keys from evdev (tested on vkms and uinput in
CI, x86_64 and arm64); release archives for x86_64, aarch64 and armv7 (glibc
2.31, 3.9–5.0 MB binaries); a Yocto layer that parses on scarthgap and
whinlatter. Not measured: any real board (phase-3/06 deferred by the user,
carried over as step 06 here), a full Yocto image build.

| Step | What | Who |
| --- | --- | --- |
| 01-scope | Version 0.1.0; GitHub Releases, crates.io, .deb, separate Yocto repo; announcements; e-mail later (done, D-050) | user |
| 01e-keyboard | Keypad and on-screen keyboard in the kit; `key` statement, `keep_focus` (D-057) | Claude |
| 01f-charts-table | TrendChart and Table | Claude |
| 01g-hmi-controls | Stepper, time/date pickers, Spinner, StatusLamp, alarms, SideNav | Claude |
| 01h-scaling | Screens scale to the display; `size: fill` takes its size (D-058) | Claude |
| 01i-image-surface | App images (`Ui::set_image`), JPEG | Claude |
| 01j-buttons-icons | Lucide icon subset, icon buttons, sizes, HoldButton, Segmented (D-060) | Claude |
| 01k-app-pump | Example app: industrial pump HMI | Claude |
| 01l-app-kiosk | Example app: coffee and vending kiosk | Claude |
| 01m-app-charger | Example app: EV charging station | Claude |
| 01n-app-thermostat | Example app: thermostat and home panel | Claude |
| 01o-app-intercom | Example app: intercom and home automation | Claude |
| 02-releases | Tagged GitHub Releases: archives + SHA256SUMS, built by CI from a tag | Claude |
| 03-install | Install paths tested on clean containers: archive, `cargo install`, .deb | Claude |
| 04-readme | README rewritten from measured numbers only; pictures from snapshots | Claude |
| 05-docs | Docs pass: one path from install to a screen on a board; troubleshooting | Claude |
| 06-device-measure | [DEVICE] board numbers (carried over from phase-3/06) | user |
| 07-announce | dev/LAUNCH.md checklist and post drafts; the user posts | both |
| 08-gate | scripts/gate_phase4.py | both |
