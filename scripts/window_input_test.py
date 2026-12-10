#!/usr/bin/env python3
"""phase-2/02c: keyboard, text input and slider drag in a real window. Run under Xvfb:

    xvfb-run -a -s "-screen 0 1024x768x24" python3 scripts/window_input_test.py [--bin PATH] [--out FILE]

Starts `dashboard --gp examples/ui/controls.gp` (screens Controls and
Fields) with GP_WATCH set, drives it with xdotool (drag, Tab, Space,
typing, Backspace, Return) and checks the values the program prints.
Prints one JSON line.
"""
import json
import os
import queue
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GP = ROOT / "examples/ui/controls.gp"


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def xdo(*a):
    subprocess.run(["xdotool", *map(str, a)], check=True, capture_output=True, timeout=10)


class App:
    def __init__(self, binary, screen, watch):
        env = dict(os.environ, GP_WATCH=watch)
        self.proc = subprocess.Popen([binary, "--gp", str(GP), "--screen", screen],
                                     stdout=subprocess.PIPE, text=True, bufsize=1, env=env)
        self.lines = queue.Queue()
        threading.Thread(target=lambda: [self.lines.put(l.strip()) for l in self.proc.stdout], daemon=True).start()
        if not self.expect({"ready": True}, 30):
            raise SystemExit(f"{screen}: window did not show its first frame")
        self.wid = subprocess.run(["xdotool", "search", "--sync", "--name", "Glidepane dashboard"],
                                  capture_output=True, text=True, timeout=10, check=True).stdout.split()[0]
        xdo("windowfocus", "--sync", self.wid)

    def expect(self, want, timeout=5.0):
        """True when a line equal to `want` (or for which `want` is true)
        arrives; other lines are skipped."""
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            if self.proc.poll() is not None and self.lines.empty():
                raise SystemExit(f"dashboard exited with {self.proc.returncode}")
            try:
                line = self.lines.get(timeout=max(0.01, end - time.monotonic()))
            except queue.Empty:
                return False
            try:
                v = json.loads(line)
                if v == want or (callable(want) and want(v)):
                    return True
            except json.JSONDecodeError:
                pass
        return False

    def move(self, x, y):
        xdo("mousemove", "--window", self.wid, int(x), int(y))
        time.sleep(0.05)

    def close(self):
        self.proc.terminate()
        self.proc.wait(timeout=10)


def main():
    binary = arg("--bin", str(ROOT / "target/release/examples/dashboard"))
    checks = []

    def check(name, ok):
        checks.append({"check": name, "passed": bool(ok)})

    a = App(binary, "Controls", "feed,pump")
    try:
        # Slider at 20,210 (300 wide, track at y 238): press at 10 %, drag to 80 % and below it.
        a.move(50, 240)
        xdo("mousedown", "1")
        check("slider press", a.expect({"feed": "0.1"}))
        a.move(120, 245)
        a.move(260, 290)
        check("slider drag below the track", a.expect({"feed": "0.8"}))
        xdo("mouseup", "1")
        xdo("key", "--window", a.wid, "Right")  # the slider kept the focus from the press
        check("slider arrow key", a.expect(lambda v: abs(float(v.get("feed", "nan")) - 0.85) < 1e-9))
        a.move(390, 290)
        xdo("click", "1")  # empty space: focus cleared
        xdo("key", "--window", a.wid, "Tab", "Tab", "Tab", "space")  # Start, IconButton, Toggle
        check("Tab to the toggle, Space", a.expect({"pump": "true"}))
    finally:
        a.close()

    b = App(binary, "Fields", "name,sent,batch")
    try:
        b.move(100, 57)
        xdo("click", "1")
        xdo("type", "--window", b.wid, "--delay", "30", "Ada")
        check("click a field, type", b.expect({"name": "Ada"}))
        xdo("key", "--window", b.wid, "BackSpace", "shift+a", "Return")
        check("Backspace, Shift", b.expect({"name": "AdA"}))
        check("Return submits", b.expect({"sent": "AdA"}))
        xdo("key", "--window", b.wid, "Tab", "ctrl+a", "Delete")
        check("Tab, Ctrl+A, Delete", b.expect({"batch": ""}))
    finally:
        b.close()

    ok = all(c["passed"] for c in checks)
    text = json.dumps({"passed": ok, "checks": checks})
    print(text)
    if "--out" in sys.argv:
        Path(arg("--out", "")).write_text(text + "\n")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
