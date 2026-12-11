#!/usr/bin/env python3
"""Touch and keys for `glidepane run` on DRM/KMS (phase-3/03), with virtual
input devices made through /dev/uinput (a multi-touch screen and a keyboard).

Checks (exit 1 if any fails):
1. Two taps on a button and Tab + Enter count three presses.
2. On a screen turned 90 degrees, a finger dragged along a slider moves it,
   and the toggle above it does not change (no click-through).
Needs root, /dev/uinput and a /dev/dri/cardN (vkms in CI).
Usage: sudo python3 scripts/touch_test.py [--bin target/release/glidepane] [--out touch.json]
"""
import fcntl, json, os, struct, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EV_SYN, EV_KEY, EV_ABS = 0, 1, 3
ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_X, ABS_MT_Y, ABS_MT_ID = 0, 1, 0x2F, 0x35, 0x36, 0x39
BTN_TOUCH, INPUT_PROP_DIRECT = 0x14A, 1
MAX = 4095


def ioc(d, nr, size):
    return (d << 30) | (size << 16) | (ord("U") << 8) | nr


class Uinput:
    def __init__(self, name, touch):
        self.f = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
        set_bit = lambda nr, v: fcntl.ioctl(self.f, ioc(1, nr, 4), v)
        set_bit(100, EV_KEY)
        if touch:
            set_bit(100, EV_ABS)
            set_bit(101, BTN_TOUCH)
            set_bit(110, INPUT_PROP_DIRECT)
            for code in (ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_X, ABS_MT_Y, ABS_MT_ID):
                set_bit(103, code)
                hi = 9 if code == ABS_MT_SLOT else 65535 if code == ABS_MT_ID else MAX
                fcntl.ioctl(self.f, ioc(1, 4, 28), struct.pack("H2x6i", code, 0, 0, hi, 0, 0, 0))
        else:
            for k in range(1, 120):
                set_bit(101, k)
        fcntl.ioctl(self.f, ioc(1, 3, 92), struct.pack("HHHH80sI", 0x03, 0x1234, 0x5678, 1, name.encode(), 0))
        fcntl.ioctl(self.f, ioc(0, 1, 0))  # UI_DEV_CREATE
        buf = bytearray(64)
        fcntl.ioctl(self.f, ioc(2, 44, 64), buf)  # UI_GET_SYSNAME
        sysname = buf.split(b"\0")[0].decode()
        d = f"/sys/class/input/{sysname}"
        for _ in range(50):
            ev = [n for n in os.listdir(d) if n.startswith("event")] if os.path.isdir(d) else []
            if ev and os.path.exists(f"/dev/input/{ev[0]}"):
                self.path = f"/dev/input/{ev[0]}"
                break
            time.sleep(0.1)
        else:
            raise RuntimeError(f"no event node for {sysname}")

    def emit(self, *events):
        for t, c, v in events:
            os.write(self.f, struct.pack("llHHi", 0, 0, t, c, v))
        os.write(self.f, struct.pack("llHHi", 0, 0, EV_SYN, 0, 0))

    def close(self):
        fcntl.ioctl(self.f, ioc(0, 2, 0))
        os.close(self.f)


class Finger:
    """One finger on the virtual panel, in display pixels."""

    def __init__(self, dev, display):
        self.dev, self.display, self.id = dev, display, 0

    def _pos(self, x, y):
        return round(x / self.display[0] * MAX), round(y / self.display[1] * MAX)

    def down(self, x, y):
        self.id += 1
        px, py = self._pos(x, y)
        self.dev.emit((EV_ABS, ABS_MT_SLOT, 0), (EV_ABS, ABS_MT_ID, self.id), (EV_ABS, ABS_MT_X, px),
                      (EV_ABS, ABS_MT_Y, py), (EV_KEY, BTN_TOUCH, 1), (EV_ABS, ABS_X, px), (EV_ABS, ABS_Y, py))

    def move(self, x, y):
        px, py = self._pos(x, y)
        self.dev.emit((EV_ABS, ABS_MT_X, px), (EV_ABS, ABS_MT_Y, py), (EV_ABS, ABS_X, px), (EV_ABS, ABS_Y, py))

    def up(self):
        self.dev.emit((EV_ABS, ABS_MT_ID, -1), (EV_KEY, BTN_TOUCH, 0))


def key(dev, code):
    dev.emit((EV_KEY, code, 1))
    dev.emit((EV_KEY, code, 0))


sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kms_test import pick_card  # noqa: E402

DEVICE = pick_card()[0]


def start(bin_, screen, inputs, *extra):
    args = [bin_, "run", screen, "--seconds", "6", "--device", DEVICE] + sum((["--input", p] for p in inputs), []) + list(extra)
    return subprocess.Popen(args, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def finish(p):
    out, err = p.communicate(timeout=60)
    lines = [l for l in out.splitlines() if l.startswith("{")]
    if p.returncode != 0 or not lines:
        raise RuntimeError(f"exit {p.returncode}: {err[-500:]}")
    return json.loads(lines[-1]), [json.loads(l) for l in lines[:-1]], err


def main():
    args = sys.argv[1:]
    bin_ = args[args.index("--bin") + 1] if "--bin" in args else os.path.join(ROOT, "target/release/glidepane")
    results, fails = {}, []

    def check(name, ok, detail=""):
        print(("ok  " if ok else "FAIL"), name, detail)
        results[name] = {"ok": bool(ok), "detail": detail}
        if not ok:
            fails.append(name)

    touch = Uinput("glidepane test touch", True)
    keys = Uinput("glidepane test keys", False)
    try:
        time.sleep(0.5)
        inputs = [touch.path, keys.path]

        # 1. hello.gp (360x200) centred in the 1024x768 vkms mode at (332, 284);
        # its button is at (24, 120) 112 x 40
        p = start(bin_, "examples/guide/hello.gp", inputs)
        time.sleep(2.0)
        f = Finger(touch, (1024, 768))
        for _ in range(2):
            f.down(332 + 80, 284 + 140)
            time.sleep(0.05)
            f.up()
            time.sleep(0.15)
        key(keys, 15)  # Tab: focus the button
        time.sleep(0.05)
        key(keys, 28)  # Enter: click it
        line, _, err = finish(p)
        results["display"] = line["display"]
        check("two taps and Tab + Enter press the button three times", line["values"].get("count") == 3,
              f"count {line['values'].get('count')}, {line['input_actions']} input actions")

        # 2. kit-input.gp (440x330) turned 90 degrees: the turned box is 330 x 440
        # at (347, 164); screen (x, y) shows at (347 + 330 - y, 164 + x).
        # Drag along the slider track (y 190) from x 40 to x 300.
        p = start(bin_, "examples/guide/kit-input.gp", inputs, "--rotate", "90")
        time.sleep(2.0)
        to = lambda x, y: (347 + 330 - y, 164 + x)
        f.down(*to(40, 190))
        for x in range(40, 301, 20):
            time.sleep(0.02)
            f.move(*to(x, 190))
        time.sleep(0.05)
        f.up()
        line, _, err = finish(p)
        v = line["values"]
        check("a drag on a turned screen moves the slider, nothing else changes",
              v.get("feed", 0) > 0.85 and v.get("pump") is True and v.get("log") is False,
              f"feed {v.get('feed')}, pump {v.get('pump')}, log {v.get('log')}")

        # 3. Ctrl+C on the grabbed keyboard stops it well before --seconds 6,
        # with the usual final line (the display was given back)
        p = start(bin_, "examples/guide/hello.gp", inputs)
        time.sleep(2.0)
        t0 = time.monotonic()
        keys.emit((EV_KEY, 29, 1))  # left Ctrl down
        key(keys, 46)  # c
        keys.emit((EV_KEY, 29, 0))
        line, _, err = finish(p)
        took = time.monotonic() - t0
        check("Ctrl+C on the grabbed keyboard stops it", took < 2.0, f"stopped {took:.2f} s after the key")
    except Exception as e:  # report and fail, never hang the job
        check("touch test ran", False, str(e)[-500:])
    finally:
        touch.close()
        keys.close()

    results["passed"] = not fails
    if "--out" in args:
        with open(args[args.index("--out") + 1], "w") as f:
            json.dump(results, f, indent=1)
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
