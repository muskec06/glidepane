#!/usr/bin/env python3
"""Checks the editor grammar (editors/vscode/syntaxes/gp.tmLanguage.json):
it parses as JSON, every pattern compiles, and it names every element,
function, keyword, type and event the language has (schema from
`gp_check --schema`, path in argv[1]; default: the debug build)."""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GRAMMAR = ROOT / "editors/vscode/syntaxes/gp.tmLanguage.json"


def patterns(node):
    if isinstance(node, dict):
        for k, v in node.items():
            if k in ("match", "begin", "end") and isinstance(v, str):
                yield v
            else:
                yield from patterns(v)
    elif isinstance(node, list):
        for v in node:
            yield from patterns(v)


def main():
    exe = sys.argv[1] if len(sys.argv) > 1 else str(ROOT / "target/debug/examples/gp_check")
    schema = json.loads(subprocess.run([exe, "--schema"], capture_output=True, text=True, check=True).stdout)
    g = json.loads(GRAMMAR.read_text())
    fails = []
    pats = list(patterns(g))
    for p in pats:
        try:
            re.compile(p)
        except re.error as e:
            fails.append(f"pattern does not compile ({e}): {p}")
    text = "\n".join(pats)
    words = (
        [e["name"] for e in schema["elements"]] + [f["name"] for f in schema["functions"]] + schema["keywords"]
        + schema["events"] + schema["easings"] + schema["builtin_names"]
        + [t.replace("<T>", "") for t in schema["types"]] + schema["control"]
    )
    for w in words:
        if not re.search(r"(?<![A-Za-z_-])" + re.escape(w) + r"(?![A-Za-z_-])", text):
            fails.append(f"the grammar does not name `{w}`")
    for f in fails:
        print("FAIL", f)
    print(f"grammar: {len(pats)} patterns, {len(words)} names, {len(fails)} problems")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
