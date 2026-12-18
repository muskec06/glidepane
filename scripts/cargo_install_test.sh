#!/usr/bin/env bash
# `cargo install glidepane` as from crates.io, but from this checkout's
# packaged crates (phase-4/03): `cargo package` all publishable crates, put
# them with the vendored dependencies into a local directory registry that
# replaces crates.io, install, run. Usage: cargo_install_test.sh [WORKDIR]
set -euo pipefail
cd "$(dirname "$0")/.."
w=${1:-$(mktemp -d)}
rm -rf "$w/vendor" "$w/root"
cargo package --workspace --locked --allow-dirty -q
cargo vendor --locked -q "$w/vendor" >/dev/null
for c in target/package/*.crate; do
  n=$(basename "$c" .crate)
  tar -C "$w/vendor" -xzf "$c"
  printf '{"files":{},"package":"%s"}' "$(sha256sum "$c" | cut -d' ' -f1)" > "$w/vendor/$n/.cargo-checksum.json"
done
cat > "$w/local.toml" <<CONFIG
[source.crates-io]
replace-with = "local"
[source.local]
directory = "$w/vendor"
CONFIG
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
(cd "$w" && cargo install glidepane --version "$version" --locked --root "$w/root" --config "$w/local.toml")
"$w/root/bin/glidepane" --version
"$w/root/bin/glidepane" render examples/guide/hello.gp --png "$w/hello.png"
echo "cargo install ok: glidepane $version"
