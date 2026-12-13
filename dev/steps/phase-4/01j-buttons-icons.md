# 01j — Buttons and icons

**Goal:** Buttons that look and behave like those on real device screens
(D-060), so the example apps (01k-01o) need no hand-drawn icons.

**Do**
- An icon set: a subset (about 60) of Lucide (ISC), vendored with its
  licence, built into the binary; `Icon { name: "power" }` next to the
  existing `d:` path form; unknown names are a lint or load error with a hint.
- Buttons: icon + label (`icon:` on `Button`), sizes (`size: "sm" | "md" |
  "lg"`; `lg` for gloves, 64 px and up), `HoldButton` (press and hold to
  confirm a dangerous action, with a fill that shows the progress, `confirm`
  event), `Segmented` (one choice of a few, `select` event), `Tile`-style
  big touch button with icon, label and value.
- Snapshots in three themes, input tests (hold released early does
  nothing), guide entries, lint-free; README and docs counts updated.

**Done when:** every new component has snapshot and input tests and is in
the kit guide; the icon licence is in the repo and in `glidepane --licences`
(or the README licence section).
**Out of scope:** the example apps (01k-01o), multi-colour icons, icon fonts.
