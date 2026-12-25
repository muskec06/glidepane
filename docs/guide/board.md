# On a board

A screen on a Linux board with a display and no desktop: `glidepane run`
draws straight to the display through DRM/KMS and reads the touch screen and
keyboard from `/dev/input`. Nothing else runs: no compositor, no X11 or
Wayland. CI runs every command on this page on the kernel's virtual display
(vkms) and virtual input devices, on x86_64 and arm64; real boards: not
measured.

Previous: [tools](tools.md) · Next: [MCP with an agent](../mcp.md) ·
[troubleshooting](troubleshooting.md).

## 1. Install

Debian or Ubuntu on arm64 or armhf (glibc 2.31 or newer): the .deb from the
release (use `armhf` on 32-bit boards):

```bash
sudo apt install ./glidepane_0.1.0_arm64.deb
```

It puts `glidepane` in `/usr/bin`, the Inter fonts beside the program and the
examples in `/usr/share/glidepane/examples`. Other distributions: the release
archive, which runs from any folder. A Yocto image: [step 5](#5-a-yocto-image).

## 2. A screen on the display

Stop the desktop first if the board runs one (`sudo systemctl stop
display-manager`): only one program can drive the display.

```bash
sudo glidepane run /usr/share/glidepane/examples/hello.gp
```

Ctrl-C (also on the board's keyboard), SIGTERM or SIGHUP stops it and gives
the display back. Events the screen emits print to stdout as
`{"event":"name"}` lines, one per event; logs go to stderr.

It runs as root: it takes the display (the DRM master) and reads the input
devices. It takes the first connected display and its preferred
mode; `--device /dev/dri/cardN` and `--mode WxH` choose others. It draws in
XRGB8888, or XBGR8888 or RGB565 when the display offers only those, with two
buffers flipped on vblank, redrawing only what changed.

## 3. Size, rotation and touch

- A screen with a fixed `size` that is larger than the display is shrunk to
  fit (`--scale auto`, the default); `--scale fit` also enlarges a smaller
  one, `--scale 2` doubles it. A screen with `size: fill` takes the display's
  size.
- `--rotate 90` (or 180, 270) turns the picture for a display mounted on its
  side; the touch screen turns with it.
- `--touch-rotate 90` turns only the touch, for a panel glued on
  differently from the display.
- Touch screens (devices marked as direct input, not touchpads) and
  keyboards are found by themselves. The first finger is the pointer;
  `--input /dev/input/eventN` names devices, `--no-input` reads none.

```bash
sudo glidepane run /usr/share/glidepane/examples/hello.gp --rotate 90 --scale fit
```

## 4. Start at boot

A systemd unit runs the screen at boot and starts it again if it stops. Save
it as `/etc/systemd/system/glidepane-app.service`:

<!-- file: yocto/meta-glidepane/recipes-graphics/glidepane/glidepane-demo/glidepane-app.service -->
```ini
[Unit]
Description=Glidepane screen on the display
After=systemd-udev-settle.service systemd-user-sessions.service
Conflicts=getty@tty1.service

[Service]
# root: glidepane run takes the DRM master and reads /dev/input
ExecStart=/usr/bin/glidepane run /usr/share/glidepane/app.gp
Restart=on-failure
RestartSec=2
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateNetwork=yes

[Install]
WantedBy=multi-user.target
```

Put your screen where the unit looks for it, then enable the unit:

```bash
sudo cp /usr/share/glidepane/examples/hello.gp /usr/share/glidepane/app.gp
sudo systemctl daemon-reload
sudo systemctl enable --now glidepane-app
```

`journalctl -u glidepane-app` shows its log. The unit has no network and
cannot write to the system.

## 5. A Yocto image

The layer [`yocto/meta-glidepane`](../../yocto/meta-glidepane/README.md)
adds the runtime, the Inter fonts and the unit above; one line in
`local.conf` or the image recipe:

```text
IMAGE_INSTALL:append = " glidepane-demo"
```

The layer's README says how to ship your own screen and which recipe to use
on older releases. CI parses the layer on scarthgap, whinlatter and master
and fetches its sources, and builds an x86_64 image and boots it in QEMU;
arm64 images: not measured.

## 6. Drive it from your program

With `--stdin`, a program in any language feeds the screen values while it
runs: one JSON object per line on stdin. The screen's events come back on
stdout, one per line, with the value of `emit name(value)`. A system
monitor whose values come from a Python script that reads `/proc` and
`/sys` once a second (`examples/board/sysmon.py`):

```bash
python3 examples/board/sysmon.py | sudo glidepane run examples/board/sysmon.gp --stdin
```

![sysmon.gp with sample values](../../snapshots/board_sysmon.png)

The lines a program can send, and what comes back:

```text
in:  {"set": {"temp": 21.5, "alarms": ["Door open"]}}
in:  {"show": "Settings", "transition": "slide", "ms": 300}
in:  {"theme": "light", "ms": 200}
in:  {"strings": "tr"}
in:  {"key": "Enter"}
in:  {"image": "@camera", "path": "frame.jpg"}
out: {"event":"start"}
out: {"event":"chosen","value":2}
out: {"error":"the screen declares no `tmp`","line":7}
```

`set` takes the values the screen declares with `in` or `out`; `image`
reads a PNG or JPEG file inside the screen's folder. A line that cannot be
applied gives an `error` line with its number and changes nothing more; the
screen keeps running when stdin ends. To read the events as well as write
values, start `glidepane run` from your program with both pipes (for
example `subprocess.Popen` in Python). A Python program that does both:

```text
import json, subprocess
p = subprocess.Popen(["glidepane", "run", "status.gp", "--stdin"],
                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
p.stdin.write(json.dumps({"set": {"temp": 30.0}}) + "\n"); p.stdin.flush()
for line in p.stdout:
    print(json.loads(line))
```

## 7. The app around it

To run the app's logic in the same process instead, write it in Rust with
the same library: [getting started, the app](getting-started.md#4-the-app). The
[example apps](examples.md) run on a display with `--kms`.
