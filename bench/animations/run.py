#!/usr/bin/env python3
"""phase-1/07: run the ten reference animations and measure them. Run under Xvfb:

    xvfb-run -a -s "-screen 0 1024x768x24" python3 bench/animations/run.py [--runs N] [--seconds S]
        [--bin PATH] [--out FILE] [--frames DIR]

Each animation runs in its own window process for S seconds (default 9: six
steps). The program reports frame time ("render": scene draw into the window
buffer), frame interval and dropped frames (interval > 25 ms while
something moves); CPU % of one core and peak RSS come from the OS (wait4) and
include start-up. With --frames, headless frame dumps at fixed times after
the first step (1500 ms) are written to DIR. Prints one JSON document.
"""
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
GP = ROOT / "bench/animations/glidepane.gp"
SCREENS = ["Gauge", "List", "Page", "Card", "Spring", "Cascade", "Ring", "Toast", "Chart", "Theme"]
# ms after the first step (1500 ms): start, early, middle, end of the longest timings
DUMP_AT = [0, 100, 250, 500, 1000]


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def run_window(binary, screen, seconds):
    env = dict(os.environ, ANIM_SECONDS=str(seconds))
    t0 = time.monotonic()
    proc = subprocess.Popen(
        [binary, "--gp", str(GP), "--screen", screen], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env
    )
    out = proc.stdout.read().decode()
    err = proc.stderr.read().decode()
    _, status, ru = os.wait4(proc.pid, 0)
    wall = time.monotonic() - t0
    proc.returncode = os.waitstatus_to_exitcode(status)
    line = next((l for l in out.splitlines() if '"mode":"anim"' in l), None)
    if proc.returncode != 0 or line is None:
        raise RuntimeError(f"{screen}: exit {proc.returncode}\n{out[-1000:]}\n{err[-1000:]}")
    r = json.loads(line)
    r["cpu_percent"] = round(100.0 * (ru.ru_utime + ru.ru_stime) / wall, 1)
    r["peak_rss_mb"] = round(ru.ru_maxrss / 1024.0, 1)  # Linux: KiB
    return r


def dump_frames(binary, screen, out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    for ms in DUMP_AT:
        png = out_dir / f"{screen.lower()}_t{ms:04d}.png"
        subprocess.run(
            [binary, "--gp", str(GP), "--screen", screen, "--png", str(png), "--at", str(1500 + ms)],
            check=True,
            capture_output=True,
            timeout=60,
        )


def summary(runs):
    med = lambda k: round(statistics.median(r[k] for r in runs), 3)
    return {
        "runs": len(runs),
        "render_median_ms": round(statistics.median(r["render"]["median_ms"] for r in runs), 3),
        "render_p99_ms": round(max(r["render"]["p99_ms"] for r in runs), 3),
        "interval_median_ms": round(statistics.median(r["interval"]["median_ms"] for r in runs), 3),
        "interval_p99_ms": round(max(r["interval"]["p99_ms"] for r in runs), 3),
        "moving_frames": sum(r["moving_frames"] for r in runs),
        "dropped": sum(r["dropped"] for r in runs),
        "cpu_percent": med("cpu_percent"),
        "peak_rss_mb": med("peak_rss_mb"),
    }


def main():
    binary = arg("--bin", str(ROOT / "target/release/examples/dashboard"))
    runs, seconds = int(arg("--runs", "1")), float(arg("--seconds", "9"))
    frames = arg("--frames", None)
    result = {
        "toolkit": "glidepane",
        "renderer": "cpu (vello_cpu) into a softbuffer window",
        "display": "Xvfb" if "DISPLAY" in os.environ else "none",
        "machine": f"{platform.machine()}, {os.cpu_count()} cpus",
        "seconds": seconds,
        "step_ms": 1500,
        "dropped_over_ms": 25,
        "note": "cpu_percent and peak_rss_mb include start-up; render is the CPU draw, without present",
        "animations": {},
    }
    for screen in SCREENS:
        raw = [run_window(binary, screen, seconds) for _ in range(runs)]
        result["animations"][screen.lower()] = summary(raw)
        if frames:
            dump_frames(binary, screen, Path(frames))
    result["dropped_total"] = sum(a["dropped"] for a in result["animations"].values())
    json.dump(result, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main()
