SUMMARY = "Glidepane runtime, prebuilt (for releases whose Rust is older than 1.96)"
DESCRIPTION = "Installs the glidepane binary from a release archive \
(glidepane-<version>-linux-<arch>.tar.gz, built against glibc 2.31; the `release` \
workflow of the Glidepane repository makes it). Set GLIDEPANE_ARCHIVE to \
its fetcher URI, e.g. in local.conf: \
GLIDEPANE_ARCHIVE = \"file:///path/glidepane-0.1.0-linux-aarch64.tar.gz\" \
or an https:// URI with ;sha256sum=..."
HOMEPAGE = "https://github.com/muskec06/glidepane"
LICENSE = "AGPL-3.0-only"
LIC_FILES_CHKSUM = "file://LICENSE;md5=eb1e647870add0502f8f010b19de32af"

GLIDEPANE_ARCHIVE ??= ""
# The version in the archive name (and its top folder)
GLIDEPANE_VERSION ??= "0.1.0"
SRC_URI = "${GLIDEPANE_ARCHIVE}"

GLIDEPANE_ARCH = "${@ {'x86_64': 'x86_64', 'aarch64': 'aarch64'}.get(d.getVar('TARGET_ARCH'), 'unsupported')}"
COMPATIBLE_HOST = "(x86_64|aarch64).*-linux"
# a glibc binary
COMPATIBLE_HOST:libc-musl = "null"

# The binary asks for its loader where Debian has it (x86_64: /lib64), an
# image without multilib has it in /lib: without this the kernel answers
# "No such file or directory" for /usr/bin/glidepane.
inherit linuxloader
DEPENDS += "patchelf-native"

# kirkstone and scarthgap unpack into WORKDIR, later releases into UNPACKDIR
S = "${@d.getVar("UNPACKDIR") or d.getVar("WORKDIR")}/glidepane-${GLIDEPANE_VERSION}-linux-${GLIDEPANE_ARCH}"

python () {
    if not d.getVar("GLIDEPANE_ARCHIVE"):
        raise bb.parse.SkipRecipe("set GLIDEPANE_ARCHIVE to a glidepane-<version>-linux-<arch>.tar.gz")
}

# empty rather than noexec: BitBake releases disagree on its value
do_configure() {
    :
}

do_compile() {
    :
}

do_install() {
    install -d ${D}${bindir}
    install -m 0755 ${S}/glidepane ${D}${bindir}/glidepane
    patchelf --set-interpreter ${@get_linuxloader(d)} ${D}${bindir}/glidepane
}

RDEPENDS:${PN} += "fonts-inter"
RPROVIDES:${PN} += "glidepane"
RCONFLICTS:${PN} += "glidepane"
INSANE_SKIP:${PN} += "already-stripped ldflags"
