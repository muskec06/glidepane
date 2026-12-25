#!/usr/bin/env bash
# Pack a release archive with the board benchmark, for a board without Rust:
#   scripts/device_bundle.sh glidepane-<version>-linux-aarch64.tar.gz out.tar.gz
# On the board, over SSH or serial (needs python3):
#   tar xzf out.tar.gz && sudo python3 glidepane-bench/scripts/device_bench.py --stop-desktop
set -euo pipefail
[ $# = 2 ] || { echo "usage: $0 ARCHIVE.tar.gz OUT.tar.gz" >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
d="$tmp/glidepane-bench"
mkdir -p "$d/scripts" "$d/results"
tar xzf "$1" -C "$d" --strip-components=1
cp "$root/scripts/device_bench.py" "$d/scripts/"
mkdir -p "$d/examples/ui" "$d/examples/guide"
cp -r "$root/examples/ui/." "$d/examples/ui/"
cp "$root/examples/guide/hello.gp" "$d/examples/guide/"
tar czf "$2" --owner=0 --group=0 -C "$tmp" glidepane-bench
