#!/usr/bin/env python3
"""Checks that every number in README.md's "Measured" table is in the
results file its row links to (phase-4/04).

A number matches a value in the file when the value, as is or converted
(bytes to MB, s to ms; a sum over a list or over sibling records), rounds to the
number with the same decimals. Usage: readme_numbers.py [README]; exit 1 on a
number that is not found.
"""
import json
from decimal import ROUND_HALF_UP, Decimal
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NUMBER = re.compile(r"(?<![\w.])\d+(?:\.\d+)?(?![\w.])")


def values(x):
    """Every number in a JSON value, and the sums and min/max of number lists."""
    out = []
    if isinstance(x, bool):
        return out
    if isinstance(x, (int, float)):
        return [float(x)]
    items = list(x.values()) if isinstance(x, dict) else x if isinstance(x, list) else []
    nums = []
    for v in items:
        sub = values(v)
        out += sub
        if isinstance(v, (int, float)) and not isinstance(v, bool):
            nums.append(float(v))
    if nums:
        out += [sum(nums), float(len(nums))]
    # a field summed over sibling records ({"gauge": {"dropped": 1}, ...})
    records = [v for v in items if isinstance(v, dict)]
    for key in {k for r in records for k in r}:
        group = [r[key] for r in records if isinstance(r.get(key), (int, float)) and not isinstance(r.get(key), bool)]
        if len(group) > 1:
            out.append(float(sum(group)))
    return out


def candidates(data):
    base = values(data)
    out = set()
    for v in base:
        for c in (v, v / 1e6, v / 1e3, v * 1e3):
            out.add(c)
    return out


def found(text: str, cands) -> bool:
    """`text` equals some candidate rounded half up to the same decimals."""
    q = Decimal(1).scaleb(-len(text.split(".")[1]) if "." in text else 0)
    n = Decimal(text)
    return any(Decimal(repr(c)).quantize(q, ROUND_HALF_UP) == n for c in cands)


def main() -> int:
    readme = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "README.md"
    text = readme.read_text()
    table = text.split("## Measured", 1)[1].split("\n## ", 1)[0]
    rows = [r for r in table.splitlines() if r.startswith("|") and "results/" in r]
    bad, checked = 0, 0
    for row in rows:
        cells = [c.strip() for c in row.strip("|").split("|")]
        result = cells[1]
        files = re.findall(r"\((results/[^)]+)\)", row)
        cands = set()
        for f in files:
            cands |= candidates(json.loads((readme.parent / f).read_text()))
        for num in NUMBER.findall(result):
            checked += 1
            if not found(num, cands):
                bad += 1
                print(f"not in {', '.join(files)}: {num}  ({cells[0]})")
    if not rows:
        print("no Measured table rows with a results link")
        return 1
    print(f"readme numbers: {checked} checked in {len(rows)} rows, {bad} not found")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
