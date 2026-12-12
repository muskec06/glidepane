// Themes of the kit (phase-2/04). Every theme defines the same tokens; the
// app picks one at run time (`Ui::set_theme`). Colours: surfaces bg, panel,
// line; text, dim; accent and on_accent (text and marks on an accent fill);
// warn, danger; shadow; press (pressed fill under text). Shape: radius (controls), radius_sm (fields, menus),
// radius_lg (cards, dialogs). Space: gap (inside a control), pad (inside a
// card). Type: family, text_sm, text_md, text_lg, text_xl. Motion: fast
// (hover, press), base (enter, leave), slow (values).

theme dark {
  bg: #0c0f14; panel: #151a22; line: #232a35; text: #e8ecf2
  dim: #8591a3; accent: #2fd6a3; on_accent: #06231a; warn: #ffb547; danger: #ff5d5d
  shadow: #000000; press: #232a35
  family: "Inter"
  radius: 10; radius_sm: 8; radius_lg: 14
  gap: 10; pad: 16
  text_sm: 12; text_md: 14; text_lg: 18; text_xl: 32
  fast: 120ms; base: 150ms; slow: 300ms
}

theme light {
  bg: #f4f6f9; panel: #ffffff; line: #d5dbe3; text: #141a23
  dim: #525d6c; accent: #00664e; on_accent: #ffffff; warn: #8a5300; danger: #a81c1c
  shadow: #3b4656; press: #d5dbe3
  family: "Inter"
  radius: 10; radius_sm: 8; radius_lg: 14
  gap: 10; pad: 16
  text_sm: 12; text_md: 14; text_lg: 18; text_xl: 32
  fast: 120ms; base: 150ms; slow: 300ms
}

// High contrast: black and white, yellow accent, square corners, larger
// type, no motion.
theme contrast {
  bg: #000000; panel: #000000; line: #ffffff; text: #ffffff
  dim: #e0e0e0; accent: #ffd400; on_accent: #000000; warn: #ff9e00; danger: #ff4040
  shadow: #000000; press: #3a3a3a
  family: "Inter"
  radius: 2; radius_sm: 2; radius_lg: 4
  gap: 12; pad: 18
  text_sm: 13; text_md: 15; text_lg: 20; text_xl: 34
  fast: 0ms; base: 0ms; slow: 0ms
}
