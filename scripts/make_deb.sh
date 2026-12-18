#!/usr/bin/env bash
# Builds glidepane_<version>_<arch>.deb from an unpacked release archive
# (phase-4/03). Usage: make_deb.sh ARCHIVE_DIR OUT_DIR
# The archive's binary and its Inter fonts go to /usr/lib/glidepane (the
# binary finds fonts/ beside itself, through the /usr/bin symlink too), so the
# package needs nothing beyond libc: `fonts-inter` is missing on Debian 11 and
# its version differs between distributions.
set -euo pipefail
src=$1 out=$2
version=$("$src/glidepane" --version 2>/dev/null | cut -d' ' -f2) || true
if [ -z "${version:-}" ]; then
  # a foreign-architecture binary cannot run here: take the version from the folder name
  version=$(basename "$src" | sed -n 's/^glidepane-\(.*\)-linux-.*$/\1/p')
fi
case "$(basename "$src")" in
  *-x86_64) arch=amd64 ;;
  *-aarch64) arch=arm64 ;;
  *-armv7) arch=armhf ;;
  *) echo "unknown architecture: $src" >&2; exit 1 ;;
esac
deb_version=${version//-/\~}
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"
install -Dm755 "$src/glidepane" "$root/usr/lib/glidepane/glidepane"
install -d "$root/usr/lib/glidepane/fonts" "$root/usr/bin"
install -m644 "$src"/fonts/*.otf "$root/usr/lib/glidepane/fonts/"
ln -s ../lib/glidepane/glidepane "$root/usr/bin/glidepane"
doc="$root/usr/share/doc/glidepane"
install -Dm644 "$src/README.md" "$doc/README.md"
install -Dm644 "$src/LICENSE" "$doc/copyright"
install -m644 "$src/fonts/LICENSE-Inter.txt" "$doc/LICENSE-Inter.txt"
# not under /usr/share/doc: minimal images (Ubuntu's) drop that folder
install -d "$root/usr/share/glidepane/examples"
install -m644 "$src"/examples/*.gp "$root/usr/share/glidepane/examples/"
size=$(du -sk "$root/usr" | cut -f1)
install -d "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CONTROL
Package: glidepane
Version: $deb_version
Architecture: $arch
Maintainer: Mustafa Keceli <52907382+muskec06@users.noreply.github.com>
Installed-Size: $size
Depends: libc6 (>= 2.31), libgcc-s1
Section: graphics
Priority: optional
Homepage: https://github.com/muskec06/glidepane
Description: declarative GUI toolkit for embedded Linux and desktop
 Glidepane draws screens written in a small UI language, in a window or on a
 display through DRM/KMS with touch input, and checks them headlessly
 (render, lint, scene dump, MCP server).
CONTROL
mkdir -p "$out"
dpkg-deb --root-owner-group -Zxz --build "$root" "$out/glidepane_${deb_version}_${arch}.deb" >/dev/null
echo "$out/glidepane_${deb_version}_${arch}.deb"
