#!/usr/bin/env python3
"""Counts the lines of the v0 reference dashboard (docs/ui-language-v0.md §8)
next to the Slint version: lines that are not blank and not // comments.
Usage: python3 scripts/count_gp_lines.py [--out results.json]"""
import json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def count(lines):
    return sum(1 for l in lines if l.strip() and not l.strip().startswith("//"))


def main():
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
