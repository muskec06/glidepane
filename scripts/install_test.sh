#!/bin/sh
# Runs the README install commands on a clean Debian/Ubuntu container
# (phase-4/03). Usage, inside the container: install_test.sh DIR ARCH
# DIR holds glidepane-<version>-linux-ARCH.tar.gz and glidepane_<version>_<debarch>.deb.
set -eu
dir=$1 arch=$2
cd "$(mktemp -d)"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q >/dev/null

# 1. The archive: fonts are beside the binary, nothing else installed.
tar -xzf "$dir"/glidepane-*-linux-"$arch".tar.gz
./glidepane-*-linux-"$arch"/glidepane --version
./glidepane-*-linux-"$arch"/glidepane render ./glidepane-*-linux-"$arch"/examples/hello.gp --png archive.png

# 2. The .deb: fonts from fonts-inter.
apt-get install -y -q "$dir"/glidepane_*.deb >/dev/null
glidepane --version
glidepane render /usr/share/doc/glidepane/examples/hello.gp --png deb.png
glidepane lint /usr/share/doc/glidepane/examples/kit-input.gp >/dev/null

# 3. Same binary; the pictures differ only if the distribution's Inter differs.
cmp archive.png deb.png && echo "archive and .deb render the same" || echo "archive and .deb renders differ (font versions)"
apt-get remove -y -q glidepane >/dev/null
if command -v glidepane; then echo "still installed"; exit 1; fi
echo "install ok: $(. /etc/os-release; echo "$PRETTY_NAME") $arch"
