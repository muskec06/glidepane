SUMMARY = "Glidepane: screens from .gp files on a display, without a compositor"
DESCRIPTION = "The glidepane command: runs a .gp screen on DRM/KMS with touch \
and keys (glidepane run), checks, lints and renders screens, and serves them \
to AI agents over MCP."
HOMEPAGE = "https://github.com/muskec06/glidepane"
LICENSE = "AGPL-3.0-only"
LIC_FILES_CHKSUM = "file://LICENSE;md5=eb1e647870add0502f8f010b19de32af"

SRC_URI = "git://github.com/muskec06/glidepane.git;protocol=https;branch=main"
# bumped with scripts/yocto_crates.py --srcrev, which also rewrites the crates
SRCREV = "05bc3c0bf19be11d95623244f17a788109068a3f"
PV = "0.0.0+git"

inherit cargo

require ${BPN}-crates.inc

# the workspace member with the `glidepane` binary
CARGO_SRC_DIR = "crates/glidepane"

RDEPENDS:${PN} += "fonts-inter"

# Glidepane needs Rust 1.96 or newer (parley 0.14): today only
# openembedded-core master (1.100); wrynose has 1.94, whinlatter 1.90. On
# those releases use glidepane-bin.
python () {
    v = (d.getVar("RUSTVERSION") or "0").rstrip("%")
    if bb.utils.vercmp_string_op(v, "1.96", "<"):
        raise bb.parse.SkipRecipe("needs Rust 1.96 or newer, this release has %s: use glidepane-bin" % v)
}
