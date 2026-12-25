#!/usr/bin/env python3
"""`glidepane run` on a real DRM/KMS device, e.g. `vkms`.

Checks, each printed as `ok` or `FAIL` (exit 1 if any fails):
1. A static screen reaches the scanout buffer pixel for pixel: the buffer
   read back (`--grab`) equals `glidepane render` of the same file.
2. Turned by 90, 180 and 270 degrees the screen read back is the same.
3. A mode the display does not have is refused with the modes it has.
4. An animated kit screen runs N frames flipped on vblank: frame interval,
   render and copy time are measured (written to --out).
Needs root (or the seat's DRM master) and a /dev/dri/cardN.
Usage: sudo python3 scripts/kms_test.py [--bin target/release/glidepane] [--out kms.json]
"""
import json, os, struct, subprocess, sys, tempfile, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def png_rgba(path):
    """Pixels of an 8-bit RGBA or RGB, non-interlaced PNG (what Glidepane writes)."""
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", path
    pos, idat, w = 8, b"", 0
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h, depth, ctype = struct.unpack(">IIBB", body[:10])
            assert depth == 8 and ctype in (2, 6), (depth, ctype)
            bpp = 4 if ctype == 6 else 3
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw = zlib.decompress(idat)
    stride = w * bpp
    out, prev = bytearray(), bytearray(stride)
    for y in range(h):
        f = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        out += line
        prev = line
    px = [tuple(out[i:i + 3]) for i in range(0, len(out), bpp)]  # RGB; alpha ignored
    return w, h, px


def driver(card):
    """What drives /dev/dri/<card>: `vkms` (on newer kernels a faux device
    named vkms), else the kernel driver (simple-framebuffer, hyperv_drm ...)."""
    dev = f"/sys/class/drm/{card}/device"
    if os.path.basename(os.path.realpath(dev)) == "vkms":
        return "vkms"
    link = dev + "/driver"
    return os.path.basename(os.readlink(link)) if os.path.islink(link) else "?"


def pick_card():
    """The vkms card if there is one (CI runners also have their own virtual
    GPU, whose flips may not wait for vblank), else the first card."""
    cards = sorted(n for n in os.listdir("/dev/dri") if n.startswith("card")) if os.path.isdir("/dev/dri") else []
    if not cards:
        sys.exit("no /dev/dri/cardN (load vkms: sudo modprobe vkms)")
    drivers = {c: driver(c) for c in cards}
    card = next((c for c in cards if drivers[c] == "vkms"), cards[0])
    return f"/dev/dri/{card}", drivers


def main():
    args = sys.argv[1:]
    bin_ = args[args.index("--bin") + 1] if "--bin" in args else os.path.join(ROOT, "target/release/glidepane")
    device, drivers = pick_card()
    tmp = tempfile.mkdtemp()
    results, fails = {"cards": drivers, "device": device, "driver": drivers[os.path.basename(device)]}, []
    print("device", device, "drivers", drivers)

    def check(name, ok, detail=""):
        print(("ok  " if ok else "FAIL"), name, detail)
        if not ok:
            fails.append(name)

    def run(*a):
        return subprocess.run([bin_, "run", *a, "--device", device, "--no-input"], cwd=ROOT, capture_output=True, text=True, timeout=120)

    screen = "examples/guide/hello.gp"
    ref = os.path.join(tmp, "render.png")
    subprocess.run([bin_, "render", screen, "--png", ref], cwd=ROOT, check=True, capture_output=True)
    want = png_rgba(ref)
    for deg in (0, 90, 180, 270):
        out = os.path.join(tmp, f"kms_{deg}.png")
        r = run(screen, "--rotate", str(deg), "--seconds", "1.5", "--grab", out)
        if r.returncode != 0:
            check(f"static screen on the display, {deg} degrees", False, r.stderr.strip()[-400:])
            continue
        line = json.loads(r.stdout.strip().splitlines()[-1])
        results.setdefault("display", line["display"])
        results.setdefault("connector", line["connector"])
        results.setdefault("refresh_hz", line["refresh_hz"])
        if deg == 0:
            results["first_frame_ms"] = line["first_frame_ms"]
        got = png_rgba(out)
        diff = sum(1 for a, b in zip(got[2], want[2]) if a != b)
        check(f"static screen on the display, {deg} degrees", got[:2] == want[:2] and diff == 0,
              f"{diff} differing pixels" if diff else "")

    # A screen turned so it does not fit is shrunk (--scale auto);
    # a `size: fill` screen takes the display size
    dw, dh = results.get("display", [1024, 768])
    k = min(dh / 800, dw / 480)
    for name, file, extra, ref_args in [
        ("an 800x480 screen turned 90 degrees is scaled to fit", "examples/guide/kit-hmi.gp", ["--rotate", "90"],
         ["--scale", repr(min(k, 1.0))]),
        ("a size: fill screen takes the display", "examples/guide/fill.gp", [], ["--display", f"{dw}x{dh}"]),
    ]:
        ref = os.path.join(tmp, "ref.png")
        out = os.path.join(tmp, "got.png")
        subprocess.run([bin_, "render", file, "--png", ref, *ref_args], cwd=ROOT, check=True, capture_output=True)
        r = run(file, *extra, "--seconds", "1.0", "--grab", out)
        if r.returncode != 0:
            check(name, False, r.stderr.strip()[-400:])
            continue
        got, want = png_rgba(out), png_rgba(ref)
        # kit-hmi animates (spinner, blinking lamp): allow a few pixels
        diff = sum(1 for i in range(0, len(want[2]), 4) if got[2][i:i + 4] != want[2][i:i + 4])
        check(name, got[:2] == want[:2] and diff < 0.01 * want[0] * want[1],
              f"{got[:2]} vs {want[:2]}, {diff} differing pixels")

    # --stdin: control lines change the screen; a bad line gives an error line
    ref = os.path.join(tmp, "status.png")
    out = os.path.join(tmp, "status-kms.png")
    subprocess.run([bin_, "render", "examples/guide/status.gp", "--png", ref], cwd=ROOT, check=True, capture_output=True)
    lines = '{"set": {"temp": 42, "alarms": []}}\n{"oops"\n{"theme": "light"}\n'
    r = subprocess.run([bin_, "run", "examples/guide/status.gp", "--stdin", "--seconds", "1.5", "--grab", out,
                        "--device", device, "--no-input"], cwd=ROOT, input=lines, capture_output=True, text=True,
                       timeout=120)
    outs = [json.loads(x) for x in r.stdout.splitlines() if x.startswith("{")]
    errs = [o for o in outs if "error" in o]
    changed = r.returncode == 0 and png_rgba(out)[2] != png_rgba(ref)[2]
    check("--stdin lines change the screen; a bad line is reported", changed and len(errs) == 1 and errs[0]["line"] == 2,
          f"exit {r.returncode}, errors {errs}, {r.stderr.strip()[-300:]}")

    # a program that writes without a pause does not keep frames from being shown
    feed = subprocess.Popen(["yes", '{"set": {"temp": 1}}\n{"set": {"temp": 2}}'], stdout=subprocess.PIPE)
    try:
        r = subprocess.run([bin_, "run", "examples/guide/status.gp", "--stdin", "--seconds", "1.5", "--device", device,
                            "--no-input"], cwd=ROOT, stdin=feed.stdout, capture_output=True, text=True, timeout=30)
        frames = json.loads(r.stdout.strip().splitlines()[-1])["frames"] if r.returncode == 0 else 0
        check("a flood of --stdin lines leaves the screen alive", frames >= 10,
              f"exit {r.returncode}, {frames} frames in 1.5 s, {r.stderr.strip()[-300:]}")
    except subprocess.TimeoutExpired:
        check("a flood of --stdin lines leaves the screen alive", False, "did not stop after --seconds 1.5")
    finally:
        feed.kill()

    r = run(screen, "--mode", "7x7", "--seconds", "0.1")
    check("a missing mode is refused", r.returncode != 0 and "modes:" in r.stderr, r.stderr.strip()[-200:])

    r = run("examples/ui/kitbench.gp", "--frames", "600")
    if r.returncode == 0:
        line = json.loads(r.stdout.strip().splitlines()[-1])
        results["kitbench"] = line
        iv = line["interval"]
        period = 1000.0 / line["refresh_hz"]
        paced = iv is not None and abs(iv["median_ms"] - period) < 0.1 * period
        check("kit screen, 600 frames flipped on vblank", line["frames"] == 600 and paced,
              f"interval median {iv['median_ms']} ms p99 {iv['p99_ms']} ms; render p99 {line['render']['p99_ms']} ms; "
              f"copy p99 {line['copy']['p99_ms']} ms")
    else:
        check("kit screen, 600 frames flipped on vblank", False, r.stderr.strip()[-400:])

    results["passed"] = not fails
    if "--out" in args:
        with open(args[args.index("--out") + 1], "w") as f:
            json.dump(results, f, indent=1)
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
