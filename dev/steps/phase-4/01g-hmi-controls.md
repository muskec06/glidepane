# 01g — HMI controls

**Goal:** The smaller controls of device screens (D-057).

**Do**
- `Stepper` (− value +, with min, max, step), `TimePicker` and `DatePicker`
  (steppers or wheels, no calendar maths beyond days per month),
  `Spinner` (busy), `StatusLamp` (off / ok / warn / alarm, optional blink),
  `AlarmBanner` and `AlarmList` (severity, time, acknowledge event),
  `SideNav` (icon + label items, selected item, `select` event).
- Snapshots in three themes, input tests, guide entries, lint-free; README
  and docs counts updated.

**Done when:** every new component has snapshot and input tests and appears
in the kit guide; `gallery.gp` or a second gallery shows them.
**Out of scope:** translations, multi-line text editing, accessibility
properties (language work, planned for the HMI kit phase).
