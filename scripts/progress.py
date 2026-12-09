#!/usr/bin/env python3
"""Prints the step table of dev/STATUS.md as counts and the next step."""
import collections, pathlib, re

text = (pathlib.Path(__file__).resolve().parent.parent / "dev/STATUS.md").read_text()
rows = re.findall(r"^\| \[([^\]]+)\]\([^)]*\) \| ([^|]+?) \| ([^|]*?) \|$", text, re.M)
states = collections.Counter(state.split()[0] for _, state, _ in rows)
phase = re.search(r"\*\*Phase:\*\* (.+)", text)
nxt = re.search(r"\*\*Next step:\*\* (.+)", text)
print(f"phase: {phase.group(1) if phase else '?'}")
print("steps: " + ", ".join(f"{k} {v}" for k, v in sorted(states.items())) + f" (of {len(rows)})")
for name, state, commit in rows:
    print(f"  {name:20} {state:10} {commit}")
print(f"next: {nxt.group(1) if nxt else '?'}")
