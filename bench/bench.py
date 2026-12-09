#!/usr/bin/env python3
"""The same dashboard in Slint, Flutter and Glidepane, measured under Xvfb.

Software OpenGL (llvmpipe) on a cloud VM: no GPU. Numbers compare the two on
this machine; they do not predict a Raspberry Pi.
Usage: python3 bench.py <out.json> <screenshot-dir>
"""
import json, os, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
GLIDEPANE = f"{ROOT}/target/release/examples/dashboard"
DISPLAY = ":88"
APPS = {
    "slint-femtovg": {"cmd": [f"{HERE}/slint-dash/target/release/slint-dash"], "env": {"SLINT_BACKEND": "winit-femtovg"}},
    "slint-software": {"cmd": [f"{HERE}/slint-dash/target/release/slint-dash"], "env": {"SLINT_BACKEND": "winit-software"}},
    "flutter": {"cmd": [f"{HERE}/flutter-dash/build/linux/x64/release/bundle/flutter_dash"], "env": {}},
    # cargo build --release -p glidepane --features gpu --example dashboard
    "glidepane-cpu": {"cmd": [GLIDEPANE], "env": {}},
    "glidepane-gpu": {"cmd": [GLIDEPANE, "--gpu"], "env": {}},
    # The same screen built in Rust (demo.rs) instead of examples/ui/dashboard.gp (phase-1/05).
    "glidepane-rust-cpu": {"cmd": [GLIDEPANE, "--rust"], "env": {}},
    "glidepane-rust-gpu": {"cmd": [GLIDEPANE, "--rust", "--gpu"], "env": {}},
}


def start(app, extra=None):
    env = dict(os.environ, DISPLAY=DISPLAY, LAUNCH_EPOCH_US=str(int(time.time() * 1e6)), **app["env"], **(extra or {}))
    return subprocess.Popen(app["cmd"], env=env, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)


def read_json_line(proc, key, timeout):
    import select
    end = time.time() + timeout
    buf = ""
    fd = proc.stdout.fileno()
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], 0.2)
        if not ready:
            if proc.poll() is not None:
                return None
            continue
        chunk = os.read(fd, 65536).decode(errors="replace")
        if not chunk:
            return None
        buf += chunk
        while "\n" in buf:
            line, buf = buf.split("\n", 1)
            try:
                data = json.loads(line)
            except ValueError:
                continue
            if isinstance(data, dict) and key in data:
                return data
    return None


def proc_tree(pid):
    out = subprocess.run(["ps", "-o", "pid=", "--ppid", str(pid)], capture_output=True, text=True).stdout.split()
    pids = [pid]
    for child in out:
        pids += proc_tree(int(child))
    return pids


def rss_kb(pid):
    total = 0
    for p in proc_tree(pid):
        try:
            for line in open(f"/proc/{p}/status"):
                if line.startswith("VmRSS:"):
                    total += int(line.split()[1])
        except OSError:
            pass
    return total


def cpu_ticks(pid):
    total = 0
    for p in proc_tree(pid):
        try:
            f = open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()
            total += int(f[11]) + int(f[12])
        except OSError:
            pass
    return total


def main():
    out_path, shots = sys.argv[1], sys.argv[2]
    os.makedirs(shots, exist_ok=True)
    xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "800x480x24"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.5)
    hz = os.sysconf("SC_CLK_TCK")
    result = {}
    try:
        for name, app in APPS.items():
            if not os.path.exists(app["cmd"][0]):
                result[name] = "not measured (not built)"
                continue
            r = {}
            firsts = []
            for _ in range(7):
                p = start(app)
                d = read_json_line(p, "first_frame_ms", 20)
                if d:
                    firsts.append(d["first_frame_ms"])
                    r["first_frame_note"] = d.get("note", "after the first rendered frame")
                p.kill(); p.wait()
                time.sleep(0.3)
            r["first_frame_ms"] = {"runs": firsts, "median": statistics.median(firsts) if firsts else None}
            # steady state: memory, CPU, screenshot
            p = start(app)
            time.sleep(4)
            t0, c0 = time.time(), cpu_ticks(p.pid)
            time.sleep(6)
            t1, c1 = time.time(), cpu_ticks(p.pid)
            r["cpu_percent_of_one_core"] = round((c1 - c0) / hz / (t1 - t0) * 100, 1)
            r["rss_mb"] = round(rss_kb(p.pid) / 1024, 1)
            subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-draw_mouse", "0", "-video_size", "800x480", "-i", DISPLAY,
                            "-frames:v", "1", os.path.join(shots, name + ".png")])
            p.kill(); p.wait()
            # frame times reported by the app
            p = start(app, {"BENCH_FRAMES": "600"})
            d = read_json_line(p, "mode", 60)
            r["frames"] = d or "not measured (no frame callback with this renderer)"
            p.kill(); p.wait()
            result[name] = r
            print(name, json.dumps(r))
    finally:
        xvfb.terminate()
    out = {"date": time.strftime("%Y-%m-%d"), "machine": machine(), "size_bytes": sizes(), "apps": result,
           "warning": "Software OpenGL (llvmpipe) under Xvfb; compares the apps on this machine only."}
    out["screenshot_diff"] = screenshot_diff(shots)
    out["gp_vs_rust"] = gp_vs_rust(result)
    json.dump(out, open(out_path, "w"), indent=1)


def rgb(path):
    """Decodes a PNG to raw RGB bytes with ffmpeg (no Python image library)."""
    return subprocess.run(["ffmpeg", "-loglevel", "error", "-i", path, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                          capture_output=True, check=True).stdout


def gp_vs_rust(result):
    """phase-1/05: the .gp screen against the Rust-built one, as ratios (gp / rust)."""
    out = {}
    for kind in ("cpu", "gpu"):
        gp, rust = result.get(f"glidepane-{kind}"), result.get(f"glidepane-rust-{kind}")
        if not isinstance(gp, dict) or not isinstance(rust, dict):
            out[kind] = "not measured"
            continue
        def frame(r):
            f = r.get("frames")
            return f["render"]["median_ms"] if isinstance(f, dict) else None
        pairs = {"first_frame_ms": (gp["first_frame_ms"]["median"], rust["first_frame_ms"]["median"]),
                 "rss_mb": (gp.get("rss_mb"), rust.get("rss_mb")),
                 "cpu_percent_of_one_core": (gp.get("cpu_percent_of_one_core"), rust.get("cpu_percent_of_one_core")),
                 "frame_render_median_ms": (frame(gp), frame(rust))}
        out[kind] = {k: {"gp": a, "rust": b, "ratio": round(a / b, 3) if a and b else None} for k, (a, b) in pairs.items()}
    return out


def screenshot_diff(shots, ref="flutter"):
    """Mean absolute channel difference (0-255) of each screenshot against
    `ref`, and the share of pixels with any channel off by more than 8.
    Screenshots are taken at different moments of the animation: moving
    parts (gauge, chart, numbers) add to the difference."""
    ref_path = os.path.join(shots, ref + ".png")
    if not os.path.exists(ref_path):
        return "not measured (no reference screenshot)"
    a = rgb(ref_path)
    out = {"reference": ref}
    for name in APPS:
        path = os.path.join(shots, name + ".png")
        if name == ref or not os.path.exists(path):
            continue
        b = rgb(path)
        if len(a) != len(b):
            out[name] = "size differs"
            continue
        diffs = [abs(x - y) for x, y in zip(a, b)]
        px = len(diffs) // 3
        off = sum(1 for i in range(px) if max(diffs[3 * i:3 * i + 3]) > 8)
        out[name] = {"mean_channel_diff": round(sum(diffs) / len(diffs), 2), "pixels_off_over_8": round(off / px, 3)}
    return out


def machine():
    cpu = next((l.split(":", 1)[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), "unknown")
    return {"arch": os.uname().machine, "cpu": cpu, "cores": os.cpu_count(),
            "ci": bool(os.environ.get("GITHUB_ACTIONS")), "runner": os.environ.get("RUNNER_NAME", "local")}


def sizes():
    def tree(path):
        return sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(path) for f in fs)
    slint = APPS["slint-femtovg"]["cmd"][0]
    flutter = os.path.dirname(APPS["flutter"]["cmd"][0])
    return {"slint_binary": os.path.getsize(slint) if os.path.exists(slint) else None,
            "flutter_bundle_total": tree(flutter) if os.path.isdir(flutter) else None,
            "glidepane_dashboard_binary": os.path.getsize(GLIDEPANE) if os.path.exists(GLIDEPANE) else None,
            "glidepane_note": "one example binary with the CPU and GPU renderers; Inter fonts are read from the system"}


if __name__ == "__main__":
    main()
