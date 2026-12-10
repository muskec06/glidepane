#!/usr/bin/env python3
"""Phase 1 gate (dev/steps/phase-1/08-gate.md).

Gate (must hold, exit 1 otherwise):
1. The dashboard written in the UI language passes its snapshot on the CPU
   and the GPU path, and the workspace tests (layout, bindings, animation,
   language) pass. Skip with --no-tests.
2. The animation results file holds all ten animations for Glidepane, Slint
   and Flutter.
Targets (reported for the user's decision, they do not fail the gate):
- per animation, Glidepane frame time and peak memory within 2x Slint and
  below Flutter. Frame time is reported two ways: the frame interval p99 (the
  same quantity for every toolkit, what a viewer sees) and each toolkit's own
  draw time (not the same quantity across toolkits; see bench/animations).
- dropped frames.
- dashboard code: UI files + glue no more than Slint's .slint + main.rs.
- the animations look as good as Flutter's: the user watches the videos.
Usage: python3 scripts/gate_phase1.py [--anim results.json] [--no-tests] [--out gate.json]
"""
import json, os, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANIM = "results/2026-12-09-animations-ci.json"
TOOLKITS = ["glidepane", "slint", "flutter"]
ANIMATIONS = ["gauge", "list", "page", "card", "spring", "cascade", "ring", "toast", "chart", "theme"]


def run_tests():
    out = {}
    for name, cmd in {
        "workspace (CPU, incl. .gp dashboard snapshot)": ["cargo", "test", "--release", "--locked", "-q", "--workspace"],
        "GPU snapshots (incl. .gp dashboard)": ["cargo", "test", "--release", "--locked", "-q", "-p", "glidepane",
                                                "--features", "gpu", "--test", "gpu"],
    }.items():
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        out[name] = r.returncode == 0
        if not out[name]:
            sys.stderr.write(r.stdout[-3000:] + r.stderr[-3000:])
    return out


def main():
    args = sys.argv[1:]
    rows, hard = [], []

    def row(kind, name, status, numbers):
        rows.append({"kind": kind, "name": name, "status": status, "numbers": numbers})

    if "--no-tests" in args:
        row("gate", "tests and .gp dashboard snapshot, CPU and GPU", "not run", "--no-tests")
    else:
        t = run_tests()
        hard.append(all(t.values()))
        row("gate", "tests and .gp dashboard snapshot, CPU and GPU", "met" if all(t.values()) else "NOT MET", t)

    path = os.path.join(ROOT, args[args.index("--anim") + 1] if "--anim" in args else ANIM)
    anim = json.load(open(path)) if os.path.exists(path) else None
    s = (anim or {}).get("summary", {})
    complete = all(a in s.get(tk, {}) for tk in TOOLKITS for a in ANIMATIONS)
    hard.append(complete)
    row("gate", "animation results: 10 animations x 3 toolkits", "met" if complete else "NOT MET",
        f"{os.path.relpath(path, ROOT)}: {sum(len(v) for v in s.values())} summaries, "
        f"{len((anim or {}).get('runs', []))} runs")
    if not complete:
        return finish(rows, hard, args)

    def ratio(a, b):
        return f"{a / b:.2f}x" if b else "n/a"

    met = {"interval": 0, "rss": 0}
    for a in ANIMATIONS:
        g, sl, fl = (s[tk][a] for tk in TOOLKITS)
        ok_i = g["interval_p99_ms"] <= 2 * sl["interval_p99_ms"] and g["interval_p99_ms"] < fl["interval_p99_ms"]
        ok_m = g["peak_rss_mb"] <= 2 * sl["peak_rss_mb"] and g["peak_rss_mb"] < fl["peak_rss_mb"]
        met["interval"] += ok_i
        met["rss"] += ok_m
        row("target", f"{a}: frame interval p99 within 2x Slint, below Flutter", "met" if ok_i else "not met",
            f"{g['interval_p99_ms']} / {sl['interval_p99_ms']} / {fl['interval_p99_ms']} ms "
            f"(vs Slint {ratio(g['interval_p99_ms'], sl['interval_p99_ms'])})")
        row("target", f"{a}: peak memory within 2x Slint, below Flutter", "met" if ok_m else "not met",
            f"{g['peak_rss_mb']} / {sl['peak_rss_mb']} / {fl['peak_rss_mb']} MB")
        row("info", f"{a}: own draw time median (different quantity per toolkit)", "-",
            f"{g['render_median_ms']} / {sl['render_median_ms']} / {fl['render_median_ms']} ms "
            f"(vs Slint {ratio(g['render_median_ms'], sl['render_median_ms'])}); CPU "
            f"{g['cpu_percent']} / {sl['cpu_percent']} / {fl['cpu_percent']} %")
    drops = {tk: sum(s[tk][a]["dropped"] for a in ANIMATIONS) for tk in TOOLKITS}
    frames = {tk: sum(s[tk][a]["moving_frames"] for a in ANIMATIONS) for tk in TOOLKITS}
    row("target", "Glidepane drops no more frames than Slint and Flutter", "met" if
        drops["glidepane"] <= min(drops["slint"], drops["flutter"]) else "not met",
        ", ".join(f"{tk} {drops[tk]} of {frames[tk]}" for tk in TOOLKITS))
    row("info", "summary", "-", f"interval target met in {met['interval']}/10, memory target met in {met['rss']}/10")

    code = json.loads(subprocess.run([sys.executable, os.path.join(ROOT, "scripts/count_gp_lines.py"), "--files"],
                                     capture_output=True, text=True, check=True).stdout)["ui_and_glue_ratio"]
    row("target", "dashboard code (UI files + glue) no more than Slint's", "met" if code["ratio"] <= 1 else "not met",
        f"{code['glidepane']} vs {code['slint']} lines = {code['ratio']}x")
    row("target", "the reference animations look as good as Flutter's", "user", "the user watches the side-by-side videos")
    return finish(rows, hard, args)


def finish(rows, hard, args):
    passed = all(hard)
    for r in rows:
        print(f"{r['kind']:7} {r['status']:9} {r['name']}: {r['numbers']}")
    print("GATE", "PASSED" if passed else "FAILED", "(targets are for the user's decision)")
    if "--out" in args:
        json.dump({"passed": passed, "rows": rows}, open(args[args.index("--out") + 1], "w"), indent=1)
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
