# Example apps

Screens as they are used on devices, each with the app side that feeds it.
The app's logic is written with `Ui::on` (the screen's events) and
`Ui::every` (its own work: reading a device, here a simulation), so the same
code runs in a window, on a display through DRM/KMS, headless and in the
tests. The screens are in `examples/apps/`, the app side in
`crates/glidepane/examples/apps/`. Every example is lint-free in the three
themes and has a test that drives its main flow.

```bash
cargo run -p glidepane --example apps -- pump                    # a window (pump, kiosk, charger, thermostat, intercom, energy, settings)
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

The drink pictures are AI-generated for this example
(examples/apps/kiosk/images/README.md).

## EV charging station

`examples/apps/charger/charger.gp`, 480 x 800 portrait ·
[app side](../../crates/glidepane/examples/apps/charger.rs) ·
[test](../../crates/glidepane/tests/app_charger.rs)

![Charging](../../snapshots/app_charger_dark.png)

- Cable and car state with `StatusLamp`; the battery charge as a ring drawn
  with two `arc` paths; power, energy, time and cost in four tiles; the
  expected end time.
- Before charging the driver picks a limit (80, 90 or 100 %) with
  `Segmented`; the app stops at that limit. Stop is a `HoldButton`.
- A fault (here simulated) stops the power and shows what happened with a
  Try again button.
- The simulation runs 60 times faster than real time; a car plugs in 2 s
  after start and the cable is unplugged 20 s after a charge. The tariff is
  an example, not an operator's price. No payment.

Pictures: [charging](../../snapshots/app_charger_dark.png) ·
[light theme](../../snapshots/app_charger_light.png) ·
[car connected](../../snapshots/app_charger_plugged.png) ·
[done](../../snapshots/app_charger_done.png) ·
[fault](../../snapshots/app_charger_fault.png)

## Thermostat and home panel

`examples/apps/thermostat/thermostat.gp`, `size: fill` (made for 800 x 480
and 1280 x 800) ·
[app side](../../crates/glidepane/examples/apps/thermostat.rs) ·
[test](../../crates/glidepane/tests/app_thermostat.rs)

```bash
cargo run -p glidepane --example apps -- thermostat --display 1280x800
```

![The thermostat](../../snapshots/app_thermostat_dark.png)

- The target on a dial drawn with two `arc` paths, with large minus and
  plus buttons; the dial also takes arrow keys when focused. Heat, Cool,
  Auto and Off with `Segmented`.
- Room, humidity and outdoor values; what the schedule does next.
- A change by hand holds until the next period starts (or Resume
  schedule); the app applies each period's temperature when it starts.
- A weekly schedule: a day with `Segmented`, four periods (Wake, Leave,
  Return, Sleep), each edited with a `TimePicker` and a `Stepper`, and Copy
  to every day.
- The clock runs 60 times faster than real time (a minute a second) and
  starts on a Wednesday just before 08:30.

Pictures: [home](../../snapshots/app_thermostat_dark.png) ·
[light theme](../../snapshots/app_thermostat_light.png) ·
[1280 x 800](../../snapshots/app_thermostat_1280x800.png) ·
[held by hand](../../snapshots/app_thermostat_held.png) ·
[schedule](../../snapshots/app_thermostat_schedule.png)

## Intercom and home panel

`examples/apps/intercom/intercom.gp`, 1024 x 600 ·
[app side](../../crates/glidepane/examples/apps/intercom.rs) ·
[test](../../crates/glidepane/tests/app_intercom.rs)

![A visitor at the door](../../snapshots/app_intercom_ringing.png)

- The door camera is an app image: the app plays a recorded clip (480 x 270
  JPEG frames, ten a second, AI-generated for this example), decodes each
  new frame and hands it over with `Ui::set_image("door", ..)`; the screen
  shows it with `image "@door"`. Only the camera's area is redrawn.
- A ring switches the panel to the door: Answer or Decline, then Mute and
  Hang up. Open door is a `HoldButton` (1 s); the door locks again after
  5 s. A call nobody answers counts as missed on the Log button until the
  log is opened.
- Home: scenes with `TileButton`, rooms with `Segmented`, a light with
  `Toggle` and brightness and blinds with `Slider`. A change by hand
  leaves the scene.
- A courier walks up and rings 5 s after start.

Pictures: [ringing](../../snapshots/app_intercom_ringing.png) ·
[talking, door open](../../snapshots/app_intercom_talking.png) ·
[home](../../snapshots/app_intercom_dark.png) ·
[light theme](../../snapshots/app_intercom_light.png) ·
[log](../../snapshots/app_intercom_log.png)

## Home energy monitor

`examples/apps/energy/energy.gp`, 800 x 480 ·
[app side](../../crates/glidepane/examples/apps/energy.rs) ·
[test](../../crates/glidepane/tests/app_energy.rs)

```bash
cargo run -p glidepane --example apps -- energy
```

![The energy monitor](../../snapshots/app_energy_dark.png)

- Solar, home, battery and grid now, each in a tile that lights up while
  power flows; the battery charge on a `Ring`.
- Six hours of solar and home power on a `TrendChart`, and today's
  totals with how much of the home was self-supplied.
- Battery mode with `Segmented`: Self use covers the home down to 10 %,
  Backup keeps 80 % for outages and refills it from the grid.
- A simulated day: the sun from 06:00 to 20:00 with passing clouds, a base
  load with breakfast, lunch and dinner peaks; an hour in six seconds,
  starting at 11:00. The test checks that the powers balance at every step.
  The figures are an example, not a measured house.

Pictures: [midday](../../snapshots/app_energy_dark.png) ·
[light theme](../../snapshots/app_energy_light.png) ·
[contrast](../../snapshots/app_energy_contrast.png) ·
[evening](../../snapshots/app_energy_evening.png)

## Device settings

`examples/apps/settings/settings.gp`, 800 x 480 ·
[app side](../../crates/glidepane/examples/apps/settings.rs) ·
[test](../../crates/glidepane/tests/app_settings.rs)

```bash
cargo run -p glidepane --example apps -- settings
```

![Device settings](../../snapshots/app_settings_dark.png)

- Wi-Fi networks with signal and lock; an open one joins at once, a
  secured one asks for its password.
- The password goes in with the on-screen `Keyboard` into a `TextField`
  with `secret: true` (dots, no copy). The app clears it after joining.
- Power: brightness, screen timeout, Restart and Power off, each behind a
  `Dialog`.
- Everything is simulated: the app side changes nothing on the machine.
  The demo password is `glidepane`.

Pictures: [Wi-Fi](../../snapshots/app_settings_dark.png) ·
[light theme](../../snapshots/app_settings_light.png) ·
[contrast](../../snapshots/app_settings_contrast.png) ·
[password](../../snapshots/app_settings_join.png) ·
[power](../../snapshots/app_settings_power.png) ·
[restart dialog](../../snapshots/app_settings_restart.png)
