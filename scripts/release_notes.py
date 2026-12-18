#!/usr/bin/env python3
"""Prints the CHANGELOG.md section of a version (the release notes).

Usage: release_notes.py VERSION [CHANGELOG]. Fails if the section is missing
or empty, so a release cannot go out without notes.
"""
import pathlib
import sys


def section(text: str, version: str) -> str:
    out, inside = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            if inside:
                break
            inside = line[3:].strip() == version
            continue
        if inside:
            out.append(line)
    return "\n".join(out).strip()


def main() -> int:
    if len(sys.argv) not in (2, 3):
        print(__doc__, file=sys.stderr)
        return 2
    version = sys.argv[1].removeprefix("v")
    path = pathlib.Path(sys.argv[2] if len(sys.argv) == 3 else "CHANGELOG.md")
    notes = section(path.read_text(), version)
    if not notes:
        print(f"no notes for {version} in {path}", file=sys.stderr)
        return 1
    print(notes)
    return 0


if __name__ == "__main__":
    sys.exit(main())
