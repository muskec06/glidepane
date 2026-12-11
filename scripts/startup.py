#!/usr/bin/env python3
"""Size and start-up of a `glidepane` binary (phase-3/04).

- process start alone: `glidepane --version`, start to exit;
- headless: `glidepane render` of the kit gallery to PNG, start to exit;
- on a display (root and a DRM device, e.g. vkms): `glidepane run` of a guide
  screen, process start to its `{"first_frame":true}` line (the first mode
  set), then SIGTERM.
Medians of N runs. Usage:
  python3 scripts/startup.py --bin PATH [--device /dev/dri/cardN] [--runs N] [--out out.json]
"""
import json, os, platform, signal, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def timed(cmd, runs):
    t = []
    for _ in range(runs):
        t0 = time.monotonic()
        subprocess.run(cmd, cwd=ROOT, check=True, capture_output=True)
        t.append((time.monotonic() - t0) * 1000)
    return {"median_ms": round(statistics.median(t), 1), "max_ms": round(max(t), 1)}


def first_frame(cmd, runs):
    t = []
    for _ in range(runs):
        t0 = time.monotonic()
        p = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        for line in p.stdout:
            if '"first_frame"' in line:
                t.append((time.monotonic() - t0) * 1000)
                break
        p.send_signal(signal.SIGTERM)
        out, err = p.communicate(timeout=30)
        if p.returncode != 0:
            raise RuntimeError(err[-500:])
    return {"median_ms": round(statistics.median(t), 1), "max_ms": round(max(t), 1)} if len(t) == runs else None


def main():
    a = sys.argv[1:]
    get = lambda f, d=None: a[a.index(f) + 1] if f in a else d
    bin_ = os.path.abspath(get("--bin", os.path.join(ROOT, "target/release/glidepane")))
    runs = int(get("--runs", "15"))
    kind = subprocess.run(["file", "-b", bin_], capture_output=True, text=True).stdout.strip()
    out = {
        "step": "phase-3/04",
        "machine": f"{platform.machine()}, {os.cpu_count()} cpus",
        "binary": os.path.basename(bin_),
        "binary_bytes": os.path.getsize(bin_),
        "static": "static" in kind,
        "file": kind[:160],
        "needs": [l.split()[0] for l in subprocess.run(["ldd", bin_], capture_output=True, text=True).stdout.splitlines()
                  if "=>" in l or l.strip().startswith("/")],
        "version_exec": timed([bin_, "--version"], runs),
        "render_gallery": timed([bin_, "render", "examples/ui/gallery.gp", "--png", "/dev/null"], runs),
    }
    dev = get("--device")
    if dev:
        out["kms_first_frame"] = first_frame(
            [bin_, "run", "examples/guide/hello.gp", "--device", dev, "--no-input", "--seconds", "10"], max(5, runs // 3))
        out["kms_device"] = dev
    else:
        out["kms_first_frame"] = "not measured (no --device)"
    print(json.dumps(out))
    if get("--out"):
        with open(get("--out"), "w") as f:
            json.dump(out, f, indent=1)


if __name__ == "__main__":
    main()
