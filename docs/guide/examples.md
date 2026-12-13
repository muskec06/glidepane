# Example apps

Screens as they are used on devices, each with the app side that feeds it.
The app's logic is written with `Ui::on` (the screen's events) and
`Ui::every` (its own work: reading a device, here a simulation), so the same
code runs in a window, on a display through DRM/KMS, headless and in the
tests. The screens are in `examples/apps/`, the app side in
`crates/glidepane/examples/apps/`. Every example is lint-free in the three
themes and has a test that drives its main flow.

```bash
cargo run -p glidepane --example apps -- pump                    # a window (pump, kiosk)
cargo run -p glidepane --example apps -- pump --png pump.png --at 5000
cargo build --release -p glidepane --example apps
sudo target/release/examples/apps pump --kms                     # a display, no compositor
```

## Feed pump HMI

`examples/apps/pump/pump.gp`, 800 x 480 ·
[app side](../../crates/glidepane/examples/apps/pump.rs) ·
[test](../../crates/glidepane/tests/app_pump.rs)

![The pump screen while it runs](../../snapshots/app_pump_dark.png)

- Live pressure, flow and motor temperature; a one-minute pressure trend
  with the setpoint and the trip limit; the alarm log with acknowledge.
- Auto mode holds a setpoint typed on an on-screen keypad; the app checks
  the value (1.0 to 6.0 bar) and the screen shows its message.
- Manual mode sets the speed with a slider. Over 6.2 bar for a second trips
  the pump: an alarm banner, Start disabled, and Reset only after the alarm
  is acknowledged.
- Start is a normal button; Stop is a `HoldButton` (hold 1.5 s), so a touch
  by accident does not stop the line.

Pictures: [running](../../snapshots/app_pump_dark.png) ·
[light theme](../../snapshots/app_pump_light.png) ·
[tripped](../../snapshots/app_pump_tripped.png) ·
[setpoint refused](../../snapshots/app_pump_setpoint_error.png)

## Coffee kiosk

`examples/apps/kiosk/kiosk.gp`, 1024 x 600 ·
[app side](../../crates/glidepane/examples/apps/kiosk.rs) ·
[test](../../crates/glidepane/tests/app_kiosk.rs)

![The kiosk menu](../../snapshots/app_kiosk_dark.png)

- A grid of drinks with pictures (`image` with `fit: cover`, JPEG files next
  to the screen). A sold-out drink is dimmed, marked and cannot be chosen.
- A drink's page: size with `Segmented`, sugar and cups with `Stepper`, the
  total worked out on the screen, and a large Brew button.
- The app owns the machine: it checks the stock and the water tank, then
  shows the brew (`Spinner`, `ProgressBar`, the current step). Cancel is a
  `HoldButton` (1 s). Out of water shows an error page instead.
- Timeouts: back to the menu 8 s after a drink is done (with a countdown)
  and 30 s after the last touch on a drink's page.

Pictures: [menu](../../snapshots/app_kiosk_dark.png) ·
[light theme](../../snapshots/app_kiosk_light.png) ·
[a drink](../../snapshots/app_kiosk_detail.png) ·
[brewing](../../snapshots/app_kiosk_brewing.png) ·
[out of water](../../snapshots/app_kiosk_error.png)

The drink pictures are simple drawings made for this example (public domain).
