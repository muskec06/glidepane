#!/usr/bin/env python3
"""Glidepane numbers on a real board ([DEVICE]).

Run from the repository root after
`cargo build --release --locked -p glidepane --bin glidepane --example kit_bench`:

  sudo python3 scripts/device_bench.py

Writes results/<date>-device-<board>.json and prints a short summary. With root
and a display that no compositor holds, it also measures on DRM/KMS:

- headless: `glidepane render` of the kit gallery and the dashboard (start to
  exit, median of N) and the peak memory of those processes; frame time of
  the dashboard (with its simulation) and the kit screen (with its script)
  from `kit_bench` (the phase-2 bench): `Ui::frame` and damage-only render;
- on the display: process start to the first frame (hello screen), the
  dashboard's first frame and memory, then the animated kit screen for 600
  frames: render, copy and frame-interval median/p99/max, peak memory.

Touch-to-pixel latency needs a camera or a test pin: not measured here.
With a release archive instead of a build: --bin <archive dir>/glidepane
(kit_bench beside it is used), or scripts/device_bundle.sh, which packs all of
it for a board without Rust. --stop-desktop stops the desktop (display manager,
or a kiosk started from the tty1 login) for the display part and starts it
again at the end; run it over SSH or serial, not in a desktop terminal.
Options: --bin PATH, --device /dev/dri/cardN, --runs N, --frames N, --out FILE, --stop-desktop.
Only the Python standard library; nothing is sent anywhere.
"""
import datetime, json, os, platform, re, signal, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def read(path, default=""):
    try:
        with open(path, "rb") as f:
            return f.read().decode(errors="replace").replace("\x00", "").strip()
    except OSError:
        return default


COMPOSITORS = ("Xorg", "Xwayland", "weston", "labwc", "wayfire", "gnome-shell", "kwin_wayland", "sway")


def compositor_running():
    return any(read(f"/proc/{p}/comm") in COMPOSITORS for p in os.listdir("/proc") if p.isdigit())


def connectors():
    """What the kernel says about each display output (no EDID)."""
    base, res = "/sys/class/drm", {}
    for n in sorted(os.listdir(base)) if os.path.isdir(base) else []:
        if re.match(r"card\d+-", n):
            res[n] = {"status": read(f"{base}/{n}/status"), "modes": list(dict.fromkeys(read(f"{base}/{n}/modes").split()))[:5]}
    return res


def systemctl(*args):
    return subprocess.run(["systemctl", *args], capture_output=True, text=True, timeout=60).returncode == 0


def in_desktop_session():
    """True in a terminal of the desktop: stopping it would end this script."""
    m = re.search(r"session-([^./]+)\.scope", read("/proc/self/cgroup"))
    if not m:
        return "user@" in read("/proc/self/cgroup")
    r = subprocess.run(["loginctl", "show-session", m.group(1), "-p", "Type", "--value"], capture_output=True, text=True)
    return r.stdout.strip() in ("x11", "wayland")


def stop_desktop():
    """Stop what holds the display; the units to start again."""
    stopped = []
    for unit in ("display-manager", "getty@tty1"):
        if compositor_running() and systemctl("is-active", "-q", unit) and systemctl("stop", unit):
            stopped.append(unit)
            for _ in range(50):
                if not compositor_running():
                    break
                time.sleep(0.1)
    return stopped


def machine():
    model = read("/proc/device-tree/model") or " ".join(
        x for x in (read("/sys/class/dmi/id/sys_vendor"), read("/sys/class/dmi/id/product_name")) if x)
    cpu = ""
    for line in read("/proc/cpuinfo").splitlines():
        if line.lower().startswith(("model name", "hardware", "cpu model")):
            cpu = line.split(":", 1)[1].strip()
            break
    mem = re.search(r"MemTotal:\s+(\d+)", read("/proc/meminfo"))
    os_name = re.search(r'PRETTY_NAME="?([^"\n]+)', read("/etc/os-release"))
    gov = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor", "unknown")
    return {
        "model": model or "unknown",
        "arch": platform.machine(),
        "cpu": cpu or "unknown",
        "cpus": os.cpu_count(),
        "ram_mb": int(mem.group(1)) // 1024 if mem else None,
        "kernel": platform.release(),
        "os": os_name.group(1) if os_name else "unknown",
        "cpu_governor": gov,
        "compositor_running": compositor_running(),
        "displays": connectors(),
    }


def ms(t):
    return {"median_ms": round(statistics.median(t), 1), "max_ms": round(max(t), 1)}


def run_timed(cmd, timeout=120):
    """Run cmd; (stdout, stderr, returncode, wall ms)."""
    t0 = time.monotonic()
    p = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        out, err = p.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        p.kill()
        out, err = p.communicate()
    wall = (time.monotonic() - t0) * 1000
    return out, err, p.returncode, wall


def peak_rss_mb(cmd, timeout=120):
    """Peak RSS of cmd, measured in a fresh child so no earlier run counts."""
    code = ("import os,resource,subprocess,sys;"
            "p=subprocess.Popen(sys.argv[1:],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);"
            "_,s,ru=os.wait4(p.pid,0);print(round(ru.ru_maxrss/1024,1))")
    r = subprocess.run([sys.executable, "-c", code] + cmd, cwd=ROOT, capture_output=True, text=True, timeout=timeout)
    try:
        return float(r.stdout.strip())
    except ValueError:
        return None


def headless(bin_, runs):
    res = {}
    for name, path in (("gallery", "examples/ui/gallery.gp"), ("dashboard", "examples/ui/dashboard.gp")):
        cmd = [bin_, "render", path, "--png", "/dev/null"]
        t = []
        for _ in range(runs):
            out, err, rc, wall = run_timed(cmd)
            if rc != 0:
                return {"error": err.strip()[-400:]}
            t.append(wall)
        res[name] = {"start_to_exit": ms(t), "peak_rss_mb": peak_rss_mb(cmd)}
    return res


def frame_times(bin_, frames):
    # beside the binary (release archives), else the cargo build's examples/
    bench = os.path.join(os.path.dirname(bin_), "kit_bench")
    if not os.path.exists(bench):
        bench = os.path.join(ROOT, "target/release/examples/kit_bench")
    if not os.path.exists(bench):
        return "not measured (kit_bench not built)"
    r = subprocess.run([bench, "--bench", str(frames)], cwd=ROOT, capture_output=True, text=True, timeout=600)
    if r.returncode != 0:
        return {"error": r.stderr.strip()[-400:]}
    d = json.loads(r.stdout)
    for s in ("kit", "dashboard"):
        d[s].pop("render_gpu", None)
    return d


def first_frame(bin_, dev, runs):
    t = []
    for _ in range(runs):
        cmd = [bin_, "run", "examples/guide/hello.gp", "--no-input", "--seconds", "10"] + (["--device", dev] if dev else [])
        t0 = time.monotonic()
        p = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        for line in p.stdout:
            if '"first_frame"' in line:
                t.append((time.monotonic() - t0) * 1000)
                break
        p.send_signal(signal.SIGTERM)
        _, err = p.communicate(timeout=30)
        if len(t) == 0:
            return {"error": err.strip()[-400:]}
    return ms(t)


def kms_screen(bin_, dev, path, frames, seconds):
    cmd = [bin_, "run", path, "--no-input", "--frames", str(frames), "--seconds", str(seconds)]
    cmd += ["--device", dev] if dev else []
    out, err, rc, _ = run_timed(cmd, timeout=300)
    line = next((l for l in out.splitlines() if '"mode":"kms"' in l), None)
    if rc != 0 or not line:
        return {"error": err.strip()[-400:] or f"exit {rc}"}
    r = json.loads(line)
    keep = ("device", "connector", "display", "refresh_hz", "screen", "frames", "render", "copy", "interval", "first_frame_ms")
    r = {k: r[k] for k in keep if k in r}
    r["peak_rss_mb"] = peak_rss_mb(cmd, timeout=300)
    return r


def on_display(bin_, dev, runs, frames):
    if os.geteuid() != 0:
        return "not measured (run with sudo for DRM/KMS)"
    print("display: first frame ...", file=sys.stderr)
    ff = first_frame(bin_, dev, max(5, runs // 2))
    if "error" in ff:
        hint = " (a compositor holds the display: add --stop-desktop and run over SSH or serial)" if compositor_running() else ""
        return {"error": ff["error"] + hint}
    k = {"first_frame_from_process_start": ff}
    print("display: dashboard ...", file=sys.stderr)
    # the dashboard is still once its enter motion ends: a few seconds show it
    k["dashboard"] = kms_screen(bin_, dev, "examples/ui/dashboard.gp", frames, 3)
    print(f"display: kit screen, {frames} frames ...", file=sys.stderr)
    k["kitbench"] = kms_screen(bin_, dev, "examples/ui/kitbench.gp", frames, max(20, frames // 20))
    return k


def main():
    a = sys.argv[1:]
    get = lambda f, d=None: a[a.index(f) + 1] if f in a else d
    packed = os.path.join(ROOT, "glidepane")  # scripts/device_bundle.sh
    built = os.path.join(ROOT, "target/release/glidepane")
    bin_ = os.path.abspath(get("--bin", packed if os.path.isfile(packed) else built))
    if not os.path.exists(bin_):
        sys.exit(f"{bin_} not found: run `cargo build --release --locked -p glidepane --bin glidepane --example kit_bench` first (Rust 1.96+, rustup.rs)")
    runs, frames, dev = int(get("--runs", "10")), int(get("--frames", "600")), get("--device")
    stop = "--stop-desktop" in a and os.geteuid() == 0
    if stop and in_desktop_session():
        sys.exit("this terminal belongs to the desktop that --stop-desktop stops: run it over SSH or serial")
    m = machine()
    print(f"board: {m['model']} ({m['arch']}, {m['cpus']} cpus, {m['ram_mb']} MB)", file=sys.stderr)
    out = {
        "step": "phase-4/06",
        "date": datetime.date.today().isoformat(),
        "machine": m,
        "glidepane": subprocess.run([bin_, "--version"], capture_output=True, text=True).stdout.strip(),
        "binary_bytes": os.path.getsize(bin_),
        "touch_to_pixel": "not measured (needs a camera or a test pin)",
    }
    print("headless render ...", file=sys.stderr)
    out["headless"] = headless(bin_, runs)
    print(f"frame time, {frames} frames ...", file=sys.stderr)
    out["headless"]["frame_time"] = frame_times(bin_, frames)
    # a dropped SSH connection must not leave the desktop stopped
    for sig in (signal.SIGHUP, signal.SIGTERM):
        signal.signal(sig, lambda n, _: sys.exit(128 + n))
    stopped = stop_desktop() if stop else []
    try:
        out["kms"] = on_display(bin_, dev, runs, frames)
    finally:
        for unit in reversed(stopped):
            systemctl("start", unit)
    slug = re.sub(r"[^a-z0-9]+", "-", m["model"].lower()).strip("-")[:40] or m["arch"]
    path = get("--out", os.path.join(ROOT, "results", f"{out['date']}-device-{slug}.json"))
    with open(path, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    uid, gid = os.environ.get("SUDO_UID"), os.environ.get("SUDO_GID")
    if uid and gid:
        os.chown(path, int(uid), int(gid))
    h, k = out["headless"], out["kms"]
    print(json.dumps({"file": os.path.relpath(path, ROOT),
                      "render_gallery_ms": h.get("gallery", {}).get("start_to_exit", {}).get("median_ms"),
                      "dashboard_render_p99_ms": (h.get("frame_time") or {}).get("dashboard", {}).get("render_cpu", {}).get("p99_ms") if isinstance(h.get("frame_time"), dict) else None,
                      "first_frame_ms": k.get("first_frame_from_process_start", {}).get("median_ms") if isinstance(k, dict) else k,
                      "kitbench_render_p99_ms": k.get("kitbench", {}).get("render", {}).get("p99_ms") if isinstance(k, dict) else None,
                      "kitbench_interval_p99_ms": k.get("kitbench", {}).get("interval", {}).get("p99_ms") if isinstance(k, dict) else None,
                      "error": (k.get("error") if isinstance(k, dict) else None) or h.get("error")}))


if __name__ == "__main__":
    main()
