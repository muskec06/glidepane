#!/usr/bin/env python3
"""Writes crates/glidepane-lang/src/icons.rs from Lucide SVG files (phase-4/01j, D-060).

  npm pack lucide-static && tar xzf lucide-static-*.tgz
  python3 scripts/lucide_icons.py package/

Each icon's circles, ellipses, rects, lines and polylines become one SVG path
string (24 x 24 grid, drawn with a 2 px round stroke). Only the names in
NAMES are kept; the licence goes to crates/glidepane-lang/LICENSE-lucide.
"""
import json, os, re, sys, xml.etree.ElementTree as ET

NAMES = """power play pause square circle-stop rotate-ccw refresh-cw settings sliders-horizontal house
thermometer droplet droplets gauge activity triangle-alert circle-alert info check x plus minus
chevron-left chevron-right chevron-up chevron-down arrow-left menu bell bell-off lock lock-open
door-open door-closed phone phone-off phone-call mic mic-off video camera volume-2 volume-x
lightbulb lightbulb-off sun moon snowflake flame fan wind blinds battery-charging plug plug-zap zap
car clock calendar timer coffee cup-soda wifi wifi-off user users history list trash-2 pencil search
wrench shield-alert factory waves leaf heater sofa bed bath tv shower-head cooking-pot milk cpu
circle-check circle-x hand ban""".split()

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def num(v):
    return float(v or 0)


def fmt(x):
    s = f"{x:.3f}".rstrip("0").rstrip(".")
    return s if s != "-0" else "0"


def ellipse(cx, cy, rx, ry):
    return (f"M{fmt(cx - rx)} {fmt(cy)}A{fmt(rx)} {fmt(ry)} 0 1 0 {fmt(cx + rx)} {fmt(cy)}"
            f"A{fmt(rx)} {fmt(ry)} 0 1 0 {fmt(cx - rx)} {fmt(cy)}Z")


NUM = r"-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?"


def absolute_start(d):
    """A path's first `m` is absolute on its own but not once paths are joined:
    `m2 2 20 20` becomes `M2 2l20 20`."""
    d = d.strip()
    if not d.startswith("m"):
        return d
    m = re.match(r"m\s*(" + NUM + r")[\s,]*(" + NUM + r")[\s,]*", d)
    rest = d[m.end():]
    if rest and not rest[0].isalpha():
        rest = "l" + rest
    return f"M{m.group(1)} {m.group(2)}" + rest


def element(e):
    tag = e.tag.split("}")[-1]
    a = e.attrib
    if tag == "path":
        return absolute_start(a["d"])
    if tag == "circle":
        return ellipse(num(a["cx"]), num(a["cy"]), num(a["r"]), num(a["r"]))
    if tag == "ellipse":
        return ellipse(num(a["cx"]), num(a["cy"]), num(a["rx"]), num(a["ry"]))
    if tag == "line":
        return f"M{fmt(num(a['x1']))} {fmt(num(a['y1']))}L{fmt(num(a['x2']))} {fmt(num(a['y2']))}"
    if tag in ("polyline", "polygon"):
        pts = re.findall(r"-?[\d.]+", a["points"])
        xy = [f"{pts[i]} {pts[i + 1]}" for i in range(0, len(pts), 2)]
        return "M" + "L".join(xy) + ("Z" if tag == "polygon" else "")
    if tag == "rect":
        x, y, w, h = num(a.get("x")), num(a.get("y")), num(a["width"]), num(a["height"])
        rx = num(a.get("rx", a.get("ry", 0)))
        ry = num(a.get("ry", rx))
        if rx == 0:
            return f"M{fmt(x)} {fmt(y)}h{fmt(w)}v{fmt(h)}h{fmt(-w)}Z"
        r = f"A{fmt(rx)} {fmt(ry)} 0 0 1 "
        return (f"M{fmt(x + rx)} {fmt(y)}H{fmt(x + w - rx)}{r}{fmt(x + w)} {fmt(y + ry)}V{fmt(y + h - ry)}"
                f"{r}{fmt(x + w - rx)} {fmt(y + h)}H{fmt(x + rx)}{r}{fmt(x)} {fmt(y + h - ry)}V{fmt(y + ry)}"
                f"{r}{fmt(x + rx)} {fmt(y)}Z")
    raise SystemExit(f"unsupported element {tag}")


def main():
    pkg = sys.argv[1]
    version = json.load(open(os.path.join(pkg, "package.json")))["version"]
    rows = []
    for n in sorted(NAMES):
        root = ET.parse(os.path.join(pkg, "icons", f"{n}.svg")).getroot()
        d = "".join(element(e) for e in root)
        rows.append(f'    ("{n}", "{d}"),')
    out = os.path.join(ROOT, "crates/glidepane-lang/src/icons.rs")
    with open(out, "w") as f:
        f.write(f"""//! Icons for `icon("name")` (phase-4/01j, D-060): {len(rows)} icons of Lucide
//! {version} (https://lucide.dev), ISC licence, some derived from Feather (MIT);
//! both licences: crates/glidepane-lang/LICENSE-lucide. Written by
//! scripts/lucide_icons.py: each icon as one SVG path on a 24 x 24 grid, drawn
//! with a 2 px round stroke.

/// (name, SVG path), sorted by name.
pub const ICONS: &[(&str, &str)] = &[
""" + "\n".join(rows) + "\n];\n\n/// The path of icon `name`.\npub fn icon(name: &str) -> Option<&'static str> {\n"
                "    ICONS.binary_search_by(|(n, _)| n.cmp(&name)).ok().map(|i| ICONS[i].1)\n}\n")
    with open(os.path.join(ROOT, "crates/glidepane-lang/LICENSE-lucide"), "w") as f:
        f.write(open(os.path.join(pkg, "LICENSE")).read())
    print(f"{len(rows)} icons -> {out}")


if __name__ == "__main__":
    main()
