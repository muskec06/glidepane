SUMMARY = "Inter typeface: the four weights the Glidepane kit uses"
HOMEPAGE = "https://rsms.me/inter/"
LICENSE = "OFL-1.1"
LIC_FILES_CHKSUM = "file://LICENSE.txt;md5=082d8cc7db39783f598b7eda8c911f9d"

SRC_URI = "https://github.com/rsms/inter/releases/download/v${PV}/Inter-${PV}.zip;subdir=inter-${PV}"
SRC_URI[sha256sum] = "9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e"

# kirkstone and scarthgap unpack into WORKDIR, later releases into UNPACKDIR
S = "${@d.getVar("UNPACKDIR") or d.getVar("WORKDIR")}/inter-${PV}"

inherit allarch

# empty rather than noexec: BitBake releases disagree on its value
do_configure() {
    :
}

do_compile() {
    :
}

# where Glidepane looks for Inter by default
do_install() {
    install -d ${D}${datadir}/fonts/opentype/inter
    for w in Regular Medium SemiBold Bold; do
        install -m 0644 ${S}/extras/otf/Inter-$w.otf ${D}${datadir}/fonts/opentype/inter/
    done
}

FILES:${PN} = "${datadir}/fonts/opentype/inter"
