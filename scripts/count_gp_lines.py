#!/usr/bin/env python3
"""Counts the lines of the reference dashboard next to the Slint version:
lines that are not blank and not // comments.

  python3 scripts/count_gp_lines.py [--out results.json]          v0 design in docs (phase-1/01)
  python3 scripts/count_gp_lines.py --files [--out results.json]  the files that run (phase-1/05)"""
import json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def count(lines):
    return sum(1 for l in lines if l.strip() and not l.strip().startswith("//"))


def lines(path, start=None, end=None):
    text = open(os.path.join(ROOT, path)).read()
    if start:
        text = text[text.index(start):text.index(end)]
    return count(text.splitlines())


def running_files():
    """The running dashboard: .gp files and the Rust around them vs Slint's .slint and main.rs."""
    gp = {f: lines(f) for f in ("crates/glidepane/kit/theme.gp", "examples/ui/dashboard.gp")}
    glue = {"crates/glidepane/examples/dashboard/gp.rs": lines("crates/glidepane/examples/dashboard/gp.rs"),
            "crates/glidepane/src/demo.rs (Sim only)": lines("crates/glidepane/src/demo.rs",
                                                             "/// The simulation of bench/slint-dash",
                                                             "/// Signals of the reference dashboard.")}
    shell = {f: lines(f) for f in ("crates/glidepane/examples/dashboard/main.rs",
                                   "crates/glidepane/examples/dashboard/window.rs")}
    slint_ui = lines("bench/slint-dash/ui/dashboard.slint")
    slint_main = lines("bench/slint-dash/src/main.rs")
    ui, app = sum(gp.values()), sum(gp.values()) + sum(glue.values())
    full = app + sum(shell.values())
    return {"glidepane_ui": gp, "glidepane_glue": glue, "glidepane_window_and_bench": shell,
            "slint": {"dashboard.slint": slint_ui, "main.rs": slint_main},
            "ui_ratio": {"glidepane": ui, "slint": slint_ui, "ratio": round(ui / slint_ui, 2)},
            "ui_and_glue_ratio": {"glidepane": app, "slint": slint_ui + slint_main, "ratio": round(app / (slint_ui + slint_main), 2)},
            "with_window_and_bench_ratio": {"glidepane": full, "slint": slint_ui + slint_main,
                                            "ratio": round(full / (slint_ui + slint_main), 2)},
            "note": "glue = gp.rs (also selects the Rust screen) + the simulation; Slint's main.rs holds its "
                    "simulation, window start and bench protocol, its window code comes from the library; "
                    "Glidepane's window.rs (winit, softbuffer, wgpu) and main.rs (bench modes) are counted separately"}


def main():
    if "--files" in sys.argv:
        out = running_files()
        print(json.dumps(out))
        if "--out" in sys.argv:
            json.dump(out, open(sys.argv[sys.argv.index("--out") + 1], "w"), indent=1)
        return
    doc = open(os.path.join(ROOT, "docs/ui-language-v0.md")).read()
    files = {}
    for name in ("theme.gp", "dashboard.gp"):
        m = re.search(r"`" + re.escape(name) + r"`:\n\n```gp\n(.*?)```", doc, re.S)
        files[name] = count(m.group(1).splitlines())
    slint = count(open(os.path.join(ROOT, "bench/slint-dash/ui/dashboard.slint")).read().splitlines())
    out = {"glidepane_v0": files, "glidepane_v0_total": sum(files.values()), "slint_dashboard_slint": slint,
           "ratio": round(sum(files.values()) / slint, 2),
           "note": "not blank, not // comment; v0 is not parsed yet (design, phase-1/01)"}
    print(json.dumps(out))
    if "--out" in sys.argv:
        json.dump(out, open(sys.argv[sys.argv.index("--out") + 1], "w"), indent=1)


if __name__ == "__main__":
    main()
