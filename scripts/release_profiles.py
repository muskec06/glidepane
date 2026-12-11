#!/usr/bin/env python3
"""Release profiles compared (phase-3/04): size of the `glidepane` binary and
speed, for the cargo profiles release (opt-level 3), release-s and release-z
(all with LTO, one codegen unit, strip, panic=abort).

Speed: CPU render time of the kit screen and the dashboard (kit_bench, 600 frames) and
`glidepane render` of the kit gallery, process start to exit (median of 15).
Usage: python3 scripts/release_profiles.py [--out results.json]
"""
import json, os, platform, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROFILES = {"release": "3", "release-s": "s", "release-z": "z"}


def sh(cmd):
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{' '.join(cmd)}\n{r.stderr[-2000:]}")
    return r.stdout


def main():
    rows = {}
    for prof, level in PROFILES.items():
        t0 = time.monotonic()
        sh(["cargo", "build", "--locked", "-q", "--profile", prof, "-p", "glidepane", "--bin", "glidepane",
            "--example", "kit_bench"])
        build_s = round(time.monotonic() - t0, 1)
        d = os.path.join(ROOT, "target", prof)
        binary = os.path.join(d, "glidepane")
        kb = json.loads(sh([os.path.join(d, "examples", "kit_bench"), "--bench", "600"]).strip().splitlines()[-1])
        times = []
        for _ in range(15):
            t = time.monotonic()
            sh([binary, "render", "examples/ui/gallery.gp", "--png", "/dev/null"])
            times.append((time.monotonic() - t) * 1000)
        rows[prof] = {
            "opt_level": level,
            "binary_bytes": os.path.getsize(binary),
            "build_s": build_s,
            "kit_render_cpu": kb["kit"]["render_cpu"],
            "kit_ui_frame": kb["kit"]["ui_frame"],
            "dashboard_render_cpu": kb["dashboard"]["render_cpu"],
            "render_gallery_ms_median": round(statistics.median(times), 1),
        }
        print(prof, rows[prof]["binary_bytes"], rows[prof]["kit_render_cpu"]["p99_ms"],
              rows[prof]["render_gallery_ms_median"], file=sys.stderr)
    out = {"step": "phase-3/04", "machine": f"{platform.machine()}, {os.cpu_count()} cpus", "profiles": rows}
    print(json.dumps(out))
    if "--out" in sys.argv:
        with open(sys.argv[sys.argv.index("--out") + 1], "w") as f:
            json.dump(out, f, indent=1)


if __name__ == "__main__":
    main()
