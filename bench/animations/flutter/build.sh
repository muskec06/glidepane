#!/usr/bin/env bash
# Builds the Flutter app (needs the Flutter SDK on PATH, see .github/workflows/bench.yml).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p fonts
cp /usr/share/fonts/opentype/inter/Inter-{Regular,SemiBold}.otf fonts/
keep=$(mktemp -d)
cp -r lib pubspec.yaml "$keep/"
flutter create --platforms=linux --project-name flutter_anims . >/dev/null
rm -rf lib && cp -r "$keep/lib" "$keep/pubspec.yaml" . && rm -rf "$keep"
# the generated runner opens 1280x720; the reference screen is 800x480
f=$(grep -rl "gtk_window_set_default_size(window, 1280, 720)" linux)
sed -i 's/gtk_window_set_default_size(window, 1280, 720)/gtk_window_set_default_size(window, 800, 480)/' "$f"
grep -q "800, 480" "$f"
flutter build linux --release
