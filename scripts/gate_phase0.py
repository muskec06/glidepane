#!/usr/bin/env python3
"""Phase 0 gate (dev/steps/phase-0/06-gate.md).

1. The reference dashboard snapshot passes on the CPU and the GPU path
   (runs the two cargo tests; skip with --no-tests).
2. The results files of steps 05a/05b exist.
3. Prints the targets of PROJECT.md §7 and the kill criteria of §10 as
   met / not met with the numbers.
Exit 0 when 1 and 2 hold and no kill criterion is triggered; the targets are
reported for the user's decision, they do not fail the gate.
Usage: python3 scripts/gate_phase0.py [--no-tests] [--out gate.json]
"""
import json, os, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WINDOW = "results/2026-12-09-dashboard-window-ci.json"
HEADLESS = {"x86_64": "results/2026-12-09-dashboard-x86_64.json", "aarch64": "results/2026-12-09-dashboard-aarch64.json"}
MB = 1_000_000  # decimal megabytes, as in the earlier results


def load(rel):
    path = os.path.join(ROOT, rel)
    return json.load(open(path)) if os.path.exists(path) else None


def code_lines(paths):
    """Non-blank lines that are not // comments."""
    n = 0
    for rel in paths:
        for line in open(os.path.join(ROOT, rel)):
            s = line.strip()
            if s and not s.startswith("//"):
                n += 1
    return n


def run_tests():
    out = {}
    for name, cmd in {
        "cpu": ["cargo", "test", "--release", "--locked", "-q", "-p", "glidepane", "--test", "scene", "reference_dashboard"],
        "gpu": ["cargo", "test", "--release", "--locked", "-q", "-p", "glidepane", "--features", "gpu", "--test", "gpu",
                "reference_dashboard"],
    }.items():
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        out[name] = r.returncode == 0 and " 0 passed" not in r.stdout
        if not out[name]:
            sys.stderr.write(r.stdout[-2000:] + r.stderr[-2000:])
    return out


def main():
    args = sys.argv[1:]
    rows, hard = [], []

    def row(kind, name, ok, numbers):
        rows.append({"kind": kind, "name": name, "status": ok, "numbers": numbers})

    # 1-2: snapshots and results
    if "--no-tests" in args:
        row("gate", "dashboard snapshot, CPU and GPU", "not run", "--no-tests")
    else:
        t = run_tests()
        ok = all(t.values())
        hard.append(ok)
        row("gate", "dashboard snapshot, CPU and GPU", "met" if ok else "NOT MET", t)
    win, heads = load(WINDOW), {a: load(p) for a, p in HEADLESS.items()}
    have = win is not None and all(heads.values())
    hard.append(have)
    row("gate", "results files exist", "met" if have else "NOT MET", [WINDOW, *HEADLESS.values()])
    if not have:
        return finish(rows, hard, args)
    apps = win["apps"]

    # §7 targets
    for arch, h in heads.items():
        gp, sl = h["runs"]["glidepane-cpu-full"]["render"]["median_ms"], h["runs"]["slint-software-full"]["render"]["median_ms"]
        row("target", f"CPU full frame within 2x Slint software ({arch})", "met" if gp <= 2 * sl else "not met",
            f"{gp:.2f} ms vs {sl:.2f} ms = {gp / sl:.2f}x")
    gpu, fl = apps["glidepane-gpu"], apps["flutter"]
    ft, fr = gpu["frames"]["render"]["median_ms"], fl["frames"]["render"]["median_ms"]
    wide = ft <= fr / 2 and gpu["rss_mb"] <= fl["rss_mb"] / 2
    row("target", "GPU path frame time and memory below Flutter by a wide margin (>= 2x)", "met" if wide else "not met",
        f"frame {ft:.1f} vs {fr:.1f} ms, RSS {gpu['rss_mb']:.0f} vs {fl['rss_mb']:.0f} MB; software Vulkan, "
        "real GPU not measured")
    cpu = apps["glidepane-cpu"]
    row("info", "CPU path vs Flutter", "-",
        f"frame {cpu['frames']['render']['median_ms']:.2f} vs {fr:.1f} ms, RSS {cpu['rss_mb']:.0f} vs {fl['rss_mb']:.0f} MB")
    sizes = {"x86_64": win["size_bytes"]["glidepane_dashboard_binary"],
             "aarch64": heads["aarch64"]["binary_bytes"]["dashboard_example_cpu_and_gpu"]}
    row("target", "release binary under 10 MB (example with CPU and GPU renderers)",
        "met" if all(s < 10 * MB for s in sizes.values()) else "not met",
        ", ".join(f"{a} {s / MB:.1f} MB" for a, s in sizes.items()))
    for name in ("glidepane-cpu", "glidepane-gpu"):
        ms = apps[name]["first_frame_ms"]["median"]
        row("target", f"first frame under 150 ms ({name}, window, Xvfb)", "met" if ms is not None and ms < 150 else "not met",
            f"{ms} ms (Slint GL {apps['slint-femtovg']['first_frame_ms']['median']}, Flutter {fl['first_frame_ms']['median']})")
    row("target", "reference animations look as good as Flutter's", "not measured", "user judgement (Phase 1)")

    # §10 kill criteria
    kill = []
    for arch, h in heads.items():
        gp, sl = h["runs"]["glidepane-cpu-full"]["render"]["median_ms"], h["runs"]["slint-software-full"]["render"]["median_ms"]
        k = gp > 4 * sl
        kill.append(k)
        row("kill", f"CPU renderer more than 4x slower than Slint ({arch})", "TRIGGERED" if k else "not triggered",
            f"{gp / sl:.2f}x")
    slint = code_lines(["bench/slint-dash/ui/dashboard.slint", "bench/slint-dash/src/main.rs"])
    glide = code_lines(["crates/glidepane/src/demo.rs", "crates/glidepane/examples/dashboard/main.rs",
                        "crates/glidepane/examples/dashboard/window.rs"])
    k = glide > 2 * slint
    kill.append(k)
    row("kill", "dashboard needs more than twice Slint's code", "TRIGGERED" if k else "not triggered",
        f"{glide} vs {slint} lines = {glide / slint:.2f}x (Glidepane counts all of demo.rs and its window code; "
        "Slint's window comes from the library)")
    hard.append(not any(kill))
    return finish(rows, hard, args)


def finish(rows, hard, args):
    passed = all(hard)
    for r in rows:
        print(f"{r['kind']:7} {r['status']:14} {r['name']}: {r['numbers']}")
    print("GATE", "PASSED" if passed else "FAILED", "(targets are for the user's decision)")
    if "--out" in args:
        json.dump({"passed": passed, "rows": rows}, open(args[args.index("--out") + 1], "w"), indent=1)
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
