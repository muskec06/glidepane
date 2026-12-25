SUMMARY = "A Glidepane screen started at boot on the display (DRM/KMS)"
DESCRIPTION = "Installs a kit screen as /usr/share/glidepane/app.gp and a \
systemd unit that runs it with `glidepane run`. Replace app.gp in a \
bbappend with your own screen."
LICENSE = "AGPL-3.0-only"
LIC_FILES_CHKSUM = "file://${COMMON_LICENSE_DIR}/AGPL-3.0-only;md5=73f1eb20517c55bf9493b7dd6e480788"

SRC_URI = "file://app.gp file://glidepane-app.service"

# kirkstone and scarthgap unpack into WORKDIR, later releases into UNPACKDIR
S = "${@d.getVar("UNPACKDIR") or d.getVar("WORKDIR")}"

inherit allarch systemd

SYSTEMD_SERVICE:${PN} = "glidepane-app.service"

# empty rather than noexec: BitBake releases disagree on its value
do_configure() {
    :
}

do_compile() {
    :
}

do_install() {
    install -d ${D}${datadir}/glidepane ${D}${systemd_system_unitdir}
    install -m 0644 ${S}/app.gp ${D}${datadir}/glidepane/app.gp
    install -m 0644 ${S}/glidepane-app.service ${D}${systemd_system_unitdir}/
}

FILES:${PN} += "${datadir}/glidepane"
RDEPENDS:${PN} += "glidepane"
