#!/usr/bin/env python3
"""phase-0/03: builds each renderer candidate on its own, runs it headless and
writes results/<date>-render-<candidate>-<arch>.json.

Usage: python3 spikes/render-spike/measure.py <out-dir> <png-dir> [--slint PATH]
GPU candidates run on Mesa software drivers (llvmpipe/lavapipe) when there is
no GPU: their numbers say how the code path behaves, not how a real GPU does.
"""
import json, os, platform, shutil, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FRAMES = 600
CANDIDATES = {
    "vello_cpu": {"feature": "cpu", "configs": [("cpu", "cpu", None, {}), ("cpu-mt", "cpu-mt", None, {})]},
    "vello_gpu": {"feature": "vello-gpu", "configs": [("gl", "vello-gpu", "gl", {}), ("vulkan", "vello-gpu", "vulkan", {})]},
    "femtovg": {"feature": "femtovg", "configs": [
        ("gles2", "femtovg", "gles2", {"MESA_GLES_VERSION_OVERRIDE": "2.0"}),
        ("gl", "femtovg", "gl", {}),
    ]},
}


def run_json(cmd, env=None, timeout=600):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=dict(os.environ, **(env or {})))
    for line in reversed(p.stdout.splitlines()):
        try:
            return json.loads(line)
        except ValueError:
            pass
    return {"error": (p.stderr or p.stdout).strip()[-400:] or f"exit {p.returncode}"}


def machine():
    cpu = next((l.split(":", 1)[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), None)
    if cpu is None:  # arm64 /proc/cpuinfo has no model name
        cpu = subprocess.run(["lscpu"], capture_output=True, text=True).stdout
        cpu = next((l.split(":", 1)[1].strip() for l in cpu.splitlines() if l.startswith("Model name")), "unknown")
    return {"arch": platform.machine(), "cpu": cpu, "cores": os.cpu_count(),
            "ci": bool(os.environ.get("GITHUB_ACTIONS")), "runner": os.environ.get("RUNNER_NAME", "local"),
            "gpu": "none (Mesa llvmpipe / lavapipe software drivers)"}


def build(feature, dest):
    subprocess.run(["cargo", "build", "--release", "--locked", "-q", "-p", "render-spike",
                    "--no-default-features", "--features", feature], cwd=ROOT, check=True)
    shutil.copy(os.path.join(ROOT, "target/release/render-spike"), dest)
    return os.path.getsize(dest)


def main():
    out_dir, png_dir = sys.argv[1], sys.argv[2]
    slint = sys.argv[sys.argv.index("--slint") + 1] if "--slint" in sys.argv else None
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs(png_dir, exist_ok=True)
    date, arch, m = time.strftime("%Y-%m-%d"), platform.machine(), machine()
    bins = {}
    for name, c in CANDIDATES.items():
        bins[name] = os.path.join(png_dir, f"render-spike-{name}")
        c["binary_bytes"] = build(c["feature"], bins[name])
    reference = os.path.join(png_dir, "vello_cpu-cpu.png")
    for name, c in CANDIDATES.items():
        result = {"candidate": name, "date": date, "machine": m, "binary_bytes": c["binary_bytes"],
                  "binary_note": "release, LTO, stripped; this renderer only + parley text; fonts are files, not included",
                  "frames": FRAMES, "configs": {}}
        for label, renderer, backend, env in c["configs"]:
            base = [bins[name], renderer] + (["--backend", backend] if backend else [])
            firsts = [run_json(base + ["--frames", "0"], env).get("first_frame_ms") for _ in range(5)]
            firsts = [f for f in firsts if f is not None]
            png = os.path.join(png_dir, f"{name}-{label}.png")
            r = run_json(base + ["--frames", str(FRAMES), "--png", png], env)
            if "error" not in r:
                r["first_frame_ms_runs"] = firsts
                r["first_frame_ms_median"] = statistics.median(firsts) if firsts else None
                r.pop("first_frame_ms", None)
                if os.path.exists(reference) and png != reference:
                    r["diff_vs_vello_cpu"] = run_json([bins["vello_cpu"], "compare", reference, png])
            result["configs"][label] = r
            print(name, label, json.dumps(r)[:300], flush=True)
        path = os.path.join(out_dir, f"{date}-render-{name}-{arch}.json")
        json.dump(result, open(path, "w"), indent=1)
    if slint and os.path.exists(slint):
        s = {"candidate": "slint-software (baseline)", "date": date, "machine": m, "binary_bytes": os.path.getsize(slint),
             "binary_note": "bench/slint-dash: winit + femtovg + software renderer in one binary"}
        s["full_repaint"] = run_json([slint, "--bench", str(FRAMES)], {"REPAINT": "full"})
        s["dirty_repaint"] = run_json([slint, "--bench", str(FRAMES)], {"REPAINT": "dirty"})
        png = os.path.join(png_dir, "slint-software.png")
        run_json([slint, "--png", png])
        s["diff_vs_vello_cpu"] = run_json([bins["vello_cpu"], "compare", reference, png])
        s["diff_note"] = "different text layout and rounding: shows how close the screens are, not an error"
        json.dump(s, open(os.path.join(out_dir, f"{date}-render-slint-software-{arch}.json"), "w"), indent=1)
        print("slint", json.dumps(s)[:300])


if __name__ == "__main__":
    main()
