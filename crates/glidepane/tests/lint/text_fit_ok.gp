// text-fit: the box fits its text (auto width, or wrapped with room).
screen S {
  size: 200, 100; fill: #101010
  text "Coolant pump" { at: 10, 10; color: #ffffff }
  text "Coolant pump" { at: 10, 40; w: 80; h: 50; wrap: true; color: #ffffff }
}
