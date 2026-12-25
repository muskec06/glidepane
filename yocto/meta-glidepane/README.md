# meta-glidepane

A Yocto/OpenEmbedded layer that puts a Glidepane screen on a board: the
runtime draws straight to the display with DRM/KMS and reads touch and keys
from evdev, so the image needs no compositor.

| Recipe | What it installs |
|---|---|
| `glidepane` | the runtime, built from source with the `cargo` class (needs Rust 1.96: openembedded-core master, garburn) |
| `glidepane-bin` | the same runtime from a release archive, for releases with an older Rust (kirkstone to wrynose) |
| `fonts-inter` | Inter 4.1 (OFL-1.1) in `/usr/share/fonts/opentype/inter` |
| `glidepane-demo` | `/usr/share/glidepane/app.gp` and `glidepane-app.service`, which runs it on boot |

## Use

Add the layer (it needs only the core layer):

```
bitbake-layers add-layer ../meta-glidepane
```

Then, in `local.conf` or your image recipe, one line:

```
IMAGE_INSTALL:append = " glidepane-demo"
```

`glidepane-demo` pulls in the runtime and the fonts. The unit needs systemd
(`INIT_MANAGER = "systemd"`). To ship your own screen, add a
`glidepane-demo_%.bbappend` that puts your `app.gp` in `FILESEXTRAPATHS`.

### Releases before garburn

Their Rust is older than 1.96 (wrynose has 1.94, whinlatter 1.90), so
`glidepane` is skipped while parsing.
Use the prebuilt binary (built against glibc 2.31) instead; `glidepane-bin`
provides `glidepane`, so nothing else changes:

```
GLIDEPANE_ARCHIVE = "file:///path/to/glidepane-0.1.0-linux-aarch64.tar.gz"
```

An `https://` URI works too; add `;sha256sum=<sum>` to it.

## Testing an image

`lib/oeqa/runtime/cases/glidepane.py` is a runtime test for `testimage`: the
boot unit is active, has not restarted and has drawn its first frame. In
`local.conf`:

```
IMAGE_CLASSES += "testimage"
TEST_SUITES = "ping ssh glidepane"
```

The image needs an SSH server (`EXTRA_IMAGE_FEATURES += "ssh-server-dropbear"`)
and a display; the one `runqemu` gives a qemux86-64 image does.

## What is checked

The `yocto` workflow parses the layer on scarthgap and whinlatter (where
`glidepane` is skipped) and on openembedded-core master, where it also
fetches every source (the git tree, all crates, Inter) and checks their
sums. The `yocto-image` workflow (by hand and weekly) builds
core-image-minimal with `glidepane-demo` for qemux86-64 on scarthgap, boots
it in QEMU and runs the test above. Measured on 2026-12-25: the test passed,
the root filesystem is a 117 MB ext4 image, and two builds from scratch on
GitHub's x86_64 runners took 2 h 40 min and 4 h 10 min
([results](../../results/2026-12-25-yocto-image-ci.json)). arm64 images and
real boards: not measured.

## Updating

`glidepane-crates.inc` is generated from `Cargo.lock`:

```
python3 scripts/yocto_crates.py --srcrev <commit>
python3 scripts/yocto_crates.py --check
```
