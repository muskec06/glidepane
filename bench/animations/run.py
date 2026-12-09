#!/usr/bin/env python3
"""phase-1/07: run the ten reference animations in each toolkit and measure
them the same way. Run under Xvfb:

    xvfb-run -a -s "-screen 0 1024x768x24" python3 bench/animations/run.py [--runs N] [--seconds S]
        [--toolkits glidepane,slint,flutter] [--frames DIR] [--videos DIR]

Every app takes `--screen NAME`, increments `step` every 1500 ms from its
start and, with ANIM_SECONDS set, prints one JSON line with every frame it drew
as [ms since start, render ms(, 1 if nothing changed before it)] before it exits. This script applies one rule to
all toolkits: a frame is "while moving" if it falls in [k*1500, k*1500 + D] for
a step k, D being the animation's timing from README.md; the interval between
two consecutive frames inside the same window is a frame interval, and one
above 25 ms is a dropped frame. "render" is each toolkit's own draw time and is
not the same quantity everywhere (see RENDER_NOTE). CPU % of one core and peak
RSS come from the OS (wait4) and include start-up. A toolkit whose binary is
missing is reported as not built. With --frames, Glidepane writes headless
frame dumps at fixed times after the first step to DIR. With --videos, one
side-by-side video per animation (ffmpeg x11grab, after the measurements).
Prints one JSON document.
"""
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
GP = HERE / "glidepane.gp"
SCREENS = ["Gauge", "List", "Page", "Card", "Spring", "Cascade", "Ring", "Toast", "Chart", "Theme"]
# Motion window after each step (ms): the timing in README.md; springs get
# their settling time.
WINDOW_MS = {"Gauge": 800, "List": 300, "Page": 400, "Card": 600, "Spring": 1000, "Cascade": 620,
             "Ring": 1000, "Toast": 250, "Chart": 400, "Theme": 300}
STEP_MS = 1500
DROPPED_MS = 25.0
DUMP_AT = [0, 100, 250, 500, 1000]  # ms after the first step
TOOLKITS = {
    "glidepane": {"bin": ROOT / "target/release/examples/dashboard", "args": ["--gp", str(GP)], "env": {}},
    "slint": {"bin": HERE / "slint/target/release/slint-anims", "args": [], "env": {"SLINT_BACKEND": "winit-femtovg"}},
    "flutter": {"bin": HERE / "flutter/build/linux/x64/release/bundle/flutter_anims", "args": [], "env": {}},
}
RENDER_NOTE = {
    "glidepane": "CPU draw of the damaged regions into the window buffer (vello_cpu), without present",
    "slint": "rendering notifier BeforeRendering -> AfterRendering (femtovg on GL; Mesa llvmpipe under Xvfb)",
    "flutter": "FrameTiming build + raster duration (Impeller/Skia on GL; Mesa llvmpipe under Xvfb)",
}


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def run_measured(tk, screen, seconds):
    """Runs one window and returns its frames plus CPU and RSS from wait4."""
    cfg = TOOLKITS[tk]
    env = dict(os.environ, ANIM_SECONDS=str(seconds), **cfg["env"])
    t0 = time.monotonic()
    proc = subprocess.Popen([str(cfg["bin"]), *cfg["args"], "--screen", screen],
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    out = proc.stdout.read().decode()
    err = proc.stderr.read().decode()
    _, status, ru = os.wait4(proc.pid, 0)
    wall = time.monotonic() - t0
    code = os.waitstatus_to_exitcode(status)
    line = next((l for l in out.splitlines() if '"mode":"anim"' in l), None)
    if code != 0 or line is None:
        raise RuntimeError(f"{tk} {screen}: exit {code}\n{out[-500:]}\n{err[-1000:]}")
    frames = json.loads(line)["frames"]
    return frames, round(100.0 * (ru.ru_utime + ru.ru_stime) / wall, 1), round(ru.ru_maxrss / 1024.0, 1)


def analyse(frames, screen, seconds):
    """The common rule: intervals and render times inside the motion windows."""
    win = WINDOW_MS[screen]
    by_step = {}
    for f in frames:
        t = f[0]
        k = int(t // STEP_MS)
        if k >= 1 and t - k * STEP_MS <= win and t <= seconds * 1000:
            by_step.setdefault(k, []).append(f)
    intervals, render = [], []
    for fs in by_step.values():
        render += [f[1] for f in fs]
        # a third field set to 1 means the toolkit had nothing to draw before
        # this frame (Glidepane skips ticks without damage): not a drop
        intervals += [b[0] - a[0] for a, b in zip(fs, fs[1:]) if not (len(b) > 2 and b[2])]
    return intervals, render


def pct(v, q):
    v = sorted(v)
    return round(v[round((len(v) - 1) * q)], 3) if v else None


def dump_frames(screen, out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    cfg = TOOLKITS["glidepane"]
    for ms in DUMP_AT:
        png = out_dir / f"{screen.lower()}_t{ms:04d}.png"
        subprocess.run([str(cfg["bin"]), *cfg["args"], "--screen", screen, "--png", str(png),
                        "--at", str(STEP_MS + ms)], check=True, capture_output=True, timeout=60)


VIDEO_S = 6.5  # steps at 1.5, 3, 4.5, 6 s


def record(tk, screen, out):
    """Records one app's window (top-left 800x480 of the Xvfb screen) to `out`.
    Recording starts with the process, so the start-up time differs between
    toolkits by up to a few hundred ms; the videos are for looking, not timing."""
    cfg = TOOLKITS[tk]
    env = dict(os.environ, ANIM_SECONDS=str(VIDEO_S + 1), **cfg["env"])
    app = subprocess.Popen([str(cfg["bin"]), *cfg["args"], "--screen", screen],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    try:
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-draw_mouse", "0", "-framerate", "30",
                        "-video_size", "800x480", "-i", os.environ["DISPLAY"] + "+0,0", "-t", str(VIDEO_S),
                        "-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p", str(out)],
                       check=True, timeout=VIDEO_S + 60)
    finally:
        app.kill()
        app.wait()


def videos(tks, out_dir):
    """One side-by-side video per animation, toolkits left to right in `tks` order."""
    out_dir.mkdir(parents=True, exist_ok=True)
    diffs = {}
    for screen in SCREENS:
        parts = []
        for tk in tks:
            part = out_dir / f"{screen.lower()}_{tk}.mp4"
            record(tk, screen, part)
            parts.append(part)
        inputs = [a for p in parts for a in ("-i", str(p))]
        stack = "".join(f"[{i}:v]" for i in range(len(parts))) + f"hstack=inputs={len(parts)}[v]"
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", *inputs, "-filter_complex", stack, "-map", "[v]",
                        "-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p",
                        str(out_dir / f"{screen.lower()}_{'-'.join(tks)}.mp4")], check=True, timeout=120)
        diffs[screen.lower()] = {tk: rest_diff(parts[0], p) for tk, p in zip(tks[1:], parts[1:])}
        for p in parts:
            p.unlink()
    return diffs


def grab(video, at):
    return subprocess.run(["ffmpeg", "-loglevel", "error", "-ss", str(at), "-i", str(video), "-frames:v", "1",
                           "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], check=True, capture_output=True).stdout


def rest_diff(a, b, at=1.2):
    """Share of pixels that differ by more than 48 in a channel between two
    recordings at `at` s, when every animation rests in state A: a check that
    the toolkits draw the same picture (the step comes at 1.5 s)."""
    x, y = grab(a, at), grab(b, at)
    n = len(x) // 3
    bad = sum(1 for i in range(0, len(x), 3) if max(abs(x[i] - y[i]), abs(x[i + 1] - y[i + 1]), abs(x[i + 2] - y[i + 2])) > 48)
    return round(bad / n, 4)


def main():
    runs, seconds = int(arg("--runs", "1")), float(arg("--seconds", "9"))
    frames_dir = arg("--frames", None)
    videos_dir = arg("--videos", None)
    wanted = arg("--toolkits", ",".join(TOOLKITS)).split(",")
    result = {
        "step": "phase-1/07",
        "display": "Xvfb" if "DISPLAY" in os.environ else "none",
        "machine": f"{platform.machine()}, {os.cpu_count()} cpus",
        "seconds": seconds,
        "step_ms": STEP_MS,
        "window_ms": WINDOW_MS,
        "dropped_over_ms": DROPPED_MS,
        "rule": "intervals between consecutive frames inside [k*step, k*step + window]; same for every toolkit",
        "render_note": {tk: RENDER_NOTE[tk] for tk in wanted},
        "note": "cpu_percent and peak_rss_mb include start-up",
        "not_built": [],
        "runs": [],
        "summary": {},
    }
    for tk in wanted:
        if not TOOLKITS[tk]["bin"].exists():
            result["not_built"].append(tk)
            continue
        summary = result["summary"].setdefault(tk, {})
        for screen in SCREENS:
            ints, rends, cpus, rss, moving = [], [], [], [], 0
            for n in range(runs):
                frames, cpu, peak = run_measured(tk, screen, seconds)
                i, r = analyse(frames, screen, seconds)
                result["runs"].append({
                    "toolkit": tk, "animation": screen.lower(), "run": n + 1, "frames": len(frames),
                    "moving_frames": len(r), "dropped": sum(x > DROPPED_MS for x in i),
                    "interval_median_ms": pct(i, 0.5), "interval_max_ms": pct(i, 1.0),
                    "render_median_ms": pct(r, 0.5), "render_p99_ms": pct(r, 0.99),
                    "cpu_percent": cpu, "peak_rss_mb": peak,
                })
                ints += i
                rends += r
                cpus.append(cpu)
                rss.append(peak)
                moving += len(r)
            summary[screen.lower()] = {
                "runs": runs, "moving_frames": moving, "dropped": sum(x > DROPPED_MS for x in ints),
                "interval_median_ms": pct(ints, 0.5), "interval_p99_ms": pct(ints, 0.99),
                "render_median_ms": pct(rends, 0.5), "render_p99_ms": pct(rends, 0.99),
                "cpu_percent": statistics.median(cpus), "peak_rss_mb": statistics.median(rss),
            }
            if tk == "glidepane" and frames_dir:
                dump_frames(screen, Path(frames_dir))
    built = [tk for tk in wanted if tk not in result["not_built"]]
    if videos_dir:
        result["rest_frame_diff_vs_" + built[0]] = videos(built, Path(videos_dir))
        result["videos"] = f"{videos_dir}/<animation>_{'-'.join(built)}.mp4, left to right: {', '.join(built)}"
    json.dump(result, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main()
