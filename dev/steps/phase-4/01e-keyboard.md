# 01e — On-screen keyboard and keypad

**Goal:** A text field on a touch screen without a physical keyboard can be
filled in: a numeric keypad and an on-screen keyboard in the kit (D-057).

**Do**
- Language: a handler statement `key expr` sends a key (a character or a key
  name, as `Ui::key`) to the focused element; `keep_focus: true` on an
  element keeps the focus where it is when the element is pressed.
- Kit (`crates/glidepane/kit/input.gp`): `Keypad` (digits, decimal point,
  minus, backspace, Enter) and `Keyboard` (layouts "en" and "tr", shift,
  a digits-and-symbols page, space, backspace, Enter), built from a `KeyCap`.
- A guide example, input tests (typing into a TextField, focus kept, shift,
  Turkish letters, Enter submits), snapshots, docs (language §6, kit guide).

**Done when:** a test types "Işık 42" into a TextField with Keyboard and
Keypad presses only, the field keeps the focus throughout, and every new
screen is lint-free in all three themes.
**Out of scope:** key repeat on hold, IME composition, other layouts,
showing the keyboard automatically (screens decide with `if`).
