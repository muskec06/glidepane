#!/usr/bin/env python3
"""phase-0/05a: the reference dashboard on Glidepane (CPU dirty/full, GPU on
gl/vulkan software drivers) next to Slint's headless software renderer.
Writes <out>/<date>-dashboard-<arch>.json and PNGs.

Usage: dashboard_measure.py <out-dir> <png-dir> <slint-dash binary>
"""
import json, os, platform, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FRAMES = "600"


def last_json(cmd, env=None):
    p = subprocess.run(cmd, capture_output=True, text=True, env=dict(os.environ, **(env or {})), timeout=900)
    for line in reversed(p.stdout.splitlines()):
        try:
            return json.loads(line)
        except ValueError:
            pass
    return {"error": (p.stderr or p.stdout).strip()[-300:]}


def main():
    out, pngs, slint = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(pngs, exist_ok=True)
    subprocess.run(["cargo", "build", "--release", "--locked", "-q", "-p", "glidepane", "--features", "gpu",
                    "--example", "dashboard", "-p", "render-spike"], cwd=ROOT, check=True)
    dash = os.path.join(ROOT, "target/release/examples/dashboard")
    spike = os.path.join(ROOT, "target/release/render-spike")
    cpu = os.path.getsize(dash)
    r = {"date": time.strftime("%Y-%m-%d"), "arch": platform.machine(), "runner": os.environ.get("RUNNER_NAME", "local"),
         "frames": int(FRAMES), "note": "headless; GPU = Mesa software drivers, not a real GPU",
         "binary_bytes": {"dashboard_example_cpu_and_gpu": cpu, "slint_dash": os.path.getsize(slint)}, "runs": {}}
    runs = {
        "glidepane-cpu-dirty": ([dash, "--bench", FRAMES], {}),
        "glidepane-cpu-full": ([dash, "--bench", FRAMES, "--full"], {}),
        # phase-1/05: the default screen is examples/ui/dashboard.gp; --rust is demo.rs
        "glidepane-rust-cpu-dirty": ([dash, "--rust", "--bench", FRAMES], {}),
        "glidepane-rust-cpu-full": ([dash, "--rust", "--bench", FRAMES, "--full"], {}),
        "glidepane-gpu-gl": ([dash, "--bench", FRAMES, "--gpu"], {"WGPU_BACKEND": "gl"}),
        "glidepane-gpu-vulkan": ([dash, "--bench", FRAMES, "--gpu"], {"WGPU_BACKEND": "vulkan"}),
        "slint-software-dirty": ([slint, "--bench", FRAMES], {"REPAINT": "dirty"}),
        "slint-software-full": ([slint, "--bench", FRAMES], {"REPAINT": "full"}),
    }
    for name, (cmd, env) in runs.items():
        r["runs"][name] = last_json(cmd, env)
        print(name, r["runs"][name], flush=True)
    shots = {"glidepane-cpu": [dash, "--png"], "glidepane-gpu": [dash, "--gpu", "--png"], "slint-software": [slint, "--png"]}
    for name, cmd in shots.items():
        png = os.path.join(pngs, f"dashboard-{name}.png")
        if name == "glidepane-gpu":
            subprocess.run([dash, "--png", png, "--gpu"], capture_output=True, timeout=300)
        else:
            subprocess.run(cmd + [png], capture_output=True, timeout=300)
    ref = os.path.join(pngs, "dashboard-glidepane-cpu.png")
    r["diff_vs_glidepane_cpu"] = {n: last_json([spike, "compare", ref, os.path.join(pngs, f"dashboard-{n}.png")])
                                  for n in ("glidepane-gpu", "slint-software")}
    path = os.path.join(out, f"{r['date']}-dashboard-{r['arch']}.json")
    json.dump(r, open(path, "w"), indent=1)
    print("wrote", path)


if __name__ == "__main__":
    main()
