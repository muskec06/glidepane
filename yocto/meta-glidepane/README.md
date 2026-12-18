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

## What is checked

The `yocto` workflow parses the layer on scarthgap and whinlatter (where
`glidepane` is skipped) and on openembedded-core master, where it also fetches every source (the git tree, all crates, Inter) and checks
their sums. A full image build is not run in CI; it has not been measured
on a board yet.

## Updating

`glidepane-crates.inc` is generated from `Cargo.lock`:

```
python3 scripts/yocto_crates.py --srcrev <commit>
python3 scripts/yocto_crates.py --check
```
