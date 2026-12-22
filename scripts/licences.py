#!/usr/bin/env python3
"""Fails if any dependency is not under a permissive licence (the project keeps to permissive licences).

Reads `cargo metadata` for the resolved graph of all targets and evaluates each
crate's SPDX expression: OR needs one allowed side, AND needs both.
Workspace members (AGPL-3.0-only) are skipped. bench/ is not part of the
workspace and is not checked (it is comparison code, not shipped).
Usage: python3 scripts/licences.py
"""
import json, re, subprocess, sys

ALLOWED = {
    "MIT", "MIT-0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause",
    "0BSD", "ISC", "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "BSL-1.0", "CC0-1.0", "Unlicense",
}


def allowed(expr):
    expr = expr.replace("/", " OR ").strip()
    tokens = re.findall(r"\(|\)|[^\s()]+(?: WITH [^\s()]+)?", expr)
    pos = 0

    def atom():
        nonlocal pos
        t = tokens[pos]; pos += 1
        if t == "(":
            v = disj()
            pos += 1  # ')'
            return v
        return t in ALLOWED

    def conj():
        nonlocal pos
        v = atom()
        while pos < len(tokens) and tokens[pos] == "AND":
            pos += 1
            v = atom() and v
        return v

    def disj():
        nonlocal pos
        v = conj()
        while pos < len(tokens) and tokens[pos] == "OR":
            pos += 1
            v = conj() or v
        return v

    try:
        return disj()
    except IndexError:
        return False


def main():
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"],
                                     check=True, capture_output=True, text=True).stdout)
    members = set(meta["workspace_members"])
    used = {n["id"] for n in meta["resolve"]["nodes"]}
    bad = []
    count = 0
    for p in meta["packages"]:
        if p["id"] in members or p["id"] not in used:
            continue
        count += 1
        lic = p.get("license")
        if not lic or not allowed(lic):
            bad.append(f"{p['name']} {p['version']}: {lic or 'no licence field'}")
    for b in bad:
        print("not permissive:", b)
    print(f"licences: {count} dependencies, {len(bad)} problems")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
