#!/usr/bin/env python3
"""phase-1/04b: real pointer input in a window. Run under Xvfb:

    xvfb-run -a -s "-screen 0 1024x768x24" python3 scripts/window_click_test.py [--bin PATH] [--out FILE]

Starts `dashboard --gp examples/ui/dashboard.gp`, clicks its buttons with
xdotool and checks the events the program prints. Prints one JSON line; the
latency is from the xdotool mouseup call to the event line (includes
starting the xdotool process).
"""
import json
import queue
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Button centres of examples/ui/dashboard.gp (row at 20,396, 760x64, gap 12, 4 x grow 1).
BUTTONS = {name: (20 + 90.5 + i * 193, 428) for i, name in enumerate(["toggle", "recipe", "alarms", "stop"])}


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def xdo(*a):
    subprocess.run(["xdotool", *map(str, a)], check=True, capture_output=True, timeout=10)


def main():
    binary = arg("--bin", str(ROOT / "target/release/examples/dashboard"))
    proc = subprocess.Popen(
        [binary, "--gp", str(ROOT / "examples/ui/dashboard.gp")], stdout=subprocess.PIPE, text=True, bufsize=1
    )
    lines = queue.Queue()
    threading.Thread(target=lambda: [lines.put(l.strip()) for l in proc.stdout], daemon=True).start()

    def wait_all(wants, timeout=5.0):
        """Time each expected line arrived (any order); None if missing."""
        seen = [None] * len(wants)
        end = time.monotonic() + timeout
        while None in seen and time.monotonic() < end:
            if proc.poll() is not None and lines.empty():
                raise SystemExit(f"dashboard exited with {proc.returncode}")
            try:
                line = json.loads(lines.get(timeout=max(0.01, end - time.monotonic())))
            except queue.Empty:
                break
            for i, w in enumerate(wants):
                if seen[i] is None and line == w:
                    seen[i] = time.monotonic()
        return seen

    def quiet(seconds):
        got = []
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            try:
                got.append(lines.get(timeout=end - time.monotonic()))
            except queue.Empty:
                break
        return got

    results, ok = [], True
    try:
        if wait_all([{"ready": True}], 30)[0] is None:
            raise SystemExit("window did not show its first frame")
        wid = subprocess.run(
            ["xdotool", "search", "--sync", "--name", "Glidepane dashboard"],
            capture_output=True, text=True, timeout=10, check=True,
        ).stdout.split()[0]

        def click(name, expect):
            x, y = BUTTONS[name]
            xdo("mousemove", "--window", wid, int(x), int(y))
            time.sleep(0.2)
            xdo("mousedown", "1")
            t0 = time.monotonic()
            xdo("mouseup", "1")
            seen = wait_all(expect)
            passed = all(s is not None for s in seen)
            results.append({"click": name, "expect": expect, "passed": passed,
                            "latency_ms": round((seen[0] - t0) * 1e3, 1) if passed else None})
            return passed

        ok &= click("stop", [{"event": "stop"}])
        ok &= click("toggle", [{"event": "toggle"}, {"running": False}])
        ok &= click("toggle", [{"event": "toggle"}, {"running": True}])
        ok &= click("recipe", [{"event": "recipe"}])
        # Pressed off any button, released on one: no click.
        xdo("mousemove", "--window", wid, 400, 200)
        xdo("mousedown", "1")
        xdo("mousemove", "--window", wid, int(BUTTONS["alarms"][0]), BUTTONS["alarms"][1])
        xdo("mouseup", "1")
        extra = quiet(1.0)
        drag_ok = not any('"event"' in l for l in extra)
        results.append({"press_outside_release_on_button": "no event", "passed": drag_ok, "lines": extra})
        ok &= drag_ok
        ok &= click("alarms", [{"event": "alarms"}])
    finally:
        proc.terminate()
        proc.wait(timeout=10)
    lat = [r["latency_ms"] for r in results if r.get("latency_ms") is not None]
    out = {"passed": bool(ok), "checks": results,
           "click_to_event_ms": {"median": sorted(lat)[len(lat) // 2] if lat else None, "max": max(lat, default=None)},
           "note": "latency includes starting the xdotool process"}
    text = json.dumps(out)
    print(text)
    if "--out" in sys.argv:
        Path(arg("--out", "")).write_text(text + "\n")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
