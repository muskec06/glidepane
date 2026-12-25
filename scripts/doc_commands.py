#!/usr/bin/env python3
"""Every shell command in the docs runs somewhere in CI.

Reads the `bash` blocks of README.md, docs/mcp.md and docs/guide/*.md. Each
command matches one rule below: either this script runs it (with --run; the
fast ones from check.sh, all of them with --all in the render workflow), or a
named CI file runs it, and that file must still contain the command (or the
named equivalent). A command no rule covers fails the check, so a new command
in the docs needs a place in CI first.

  python3 scripts/doc_commands.py                  # classify, check the CI files
  python3 scripts/doc_commands.py --run BIN        # also run the glidepane commands with BIN
  python3 scripts/doc_commands.py --run BIN --all  # also cargo builds, examples and windows
"""
import os
import re
import shlex
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# (pattern, kind, where): kind "cli" and "cargo" and "window" are run here;
# "ci" names a file that has to contain `where[1]` (default: the command).
RULES = [
    (r"(target/release/)?glidepane (check|lint|dump|render|fmt --check) ", "cli", None),
    (r"(target/release/)?glidepane mcp --allow-dir \S+$", "mcp", None),
    (r"\./glidepane-0\.1\.0-linux-x86_64/glidepane render ", "ci", ("scripts/install_test.sh", "/glidepane render ./glidepane-*-linux-\"$arch\"/examples/hello.gp")),
    (r"(curl -LO https://github\.com/muskec06/glidepane/releases/download/|tar -xzf glidepane-)", "ci", ("scripts/install_test.sh", "tar -xzf")),
    (r"sudo apt install \./glidepane_0\.1\.0_(amd64|arm64)\.deb$", "ci", ("scripts/install_test.sh", "apt-get install -y -q --no-install-recommends \"$dir\"/glidepane_")),
    (r"cargo install glidepane$", "ci", ("scripts/cargo_install_test.sh", "cargo install")),
    (r"sudo glidepane run (/usr/share/glidepane/examples|examples/guide)/hello\.gp( --rotate 90 --scale fit)?$", "ci", (".github/workflows/kms.yml", "glidepane run /usr/share/glidepane/examples/hello.gp")),
    (r"sudo cp /usr/share/glidepane/examples/hello\.gp /usr/share/glidepane/app\.gp$", "ci", (".github/workflows/kms.yml", None)),
    (r"sudo systemctl (daemon-reload|enable --now glidepane-app)$", "ci", (".github/workflows/kms.yml", None)),
    (r"python3 examples/board/sysmon\.py \| sudo glidepane run examples/board/sysmon\.gp --stdin$", "ci", (".github/workflows/kms.yml", "glidepane run examples/board/sysmon.gp --stdin")),
    (r"sudo target/release/examples/apps pump --kms$", "ci", (".github/workflows/kms.yml", "target/release/examples/apps pump --kms")),
    (r"cargo build --release -p glidepane( --example apps)?$", "cargo", None),
    (r"cargo run (--release )?-p glidepane --example (apps|guide_app) -- \S+( --png \S+ --at \d+| --display \d+x\d+)?$", "cargo", None),
    (r"cargo run --release -p glidepane --example dashboard -- --gp \S+$", "cargo", None),
    # needs Claude Code and an account: not run
    (r"claude mcp add glidepane -- glidepane mcp --allow-dir /path/to/screens$", "manual", "needs Claude Code"),
]


def commands():
    pages = [ROOT / "README.md", ROOT / "docs/mcp.md", *sorted((ROOT / "docs/guide").glob("*.md"))]
    for page in pages:
        on = False
        for n, line in enumerate(page.read_text().splitlines(), 1):
            if line.startswith("```"):
                on = line.strip() == "```bash" and not on
                continue
            if on and line.strip():
                cmd = re.sub(r"\s+#.*$", "", line).strip()
                yield f"{page.relative_to(ROOT)}:{n}", cmd


def rule(cmd):
    for pat, kind, where in RULES:
        if re.match(pat, cmd):
            return kind, where
    return None, None


def run(cmd, binary, work, window=False):
    argv = shlex.split(cmd)
    if argv[0] in ("glidepane", "target/release/glidepane"):
        argv[0] = binary
    if argv[0] == "cargo":
        argv[1:1] = ["-q"]
        argv.insert(argv.index("-p"), "--locked")
        for i, a in enumerate(argv):  # outputs go to the work folder
            if a.endswith(".png") and i > 0 and argv[i - 1] in ("--png", "--"):
                argv[i] = str(Path(work) / a)
        if window and "--png" not in argv and argv[1:3] != ["-q", "build"] and not any(a.endswith(".png") for a in argv):
            p = subprocess.Popen(argv, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
            time.sleep(8)
            alive = p.poll() is None
            p.kill()
            err = p.communicate()[1]
            return alive, err[-400:]
        r = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=1800)
        return r.returncode == 0, r.stderr[-400:]
    for i, a in enumerate(argv):
        if a.endswith(".png"):
            argv[i] = str(Path(work) / a)
    stdin = None
    if "mcp" in argv:
        stdin = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}\n'
    r = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=120, input=stdin)
    ok = r.returncode == 0
    if "lint" in argv and "-bad" in cmd:
        ok = r.returncode != 0 and bool(r.stdout.strip())  # the page shows a file with lints
    if "mcp" in argv:
        ok = ok and '"serverInfo"' in r.stdout
    return ok, (r.stderr or r.stdout)[-400:]


def main():
    args = sys.argv[1:]
    binary = args[args.index("--run") + 1] if "--run" in args else None
    full = "--all" in args
    fails, counts = [], {}
    with tempfile.TemporaryDirectory() as work:
        for at, cmd in commands():
            kind, where = rule(cmd)
            counts[kind] = counts.get(kind, 0) + 1
            if kind is None:
                fails.append(f"{at}: no CI runs `{cmd}` (add it to scripts/doc_commands.py)")
            elif kind == "ci":
                f, text = where
                if (text or cmd.removeprefix("sudo ")) not in (ROOT / f).read_text():
                    fails.append(f"{at}: {f} no longer runs `{text or cmd}`")
            elif binary and (kind in ("cli", "mcp") or (full and kind in ("cargo", "window"))):
                ok, out = run(cmd, os.path.abspath(binary), work, window=full)
                print(("ok   " if ok else "FAIL ") + f"{at}: {cmd}")
                if not ok:
                    fails.append(f"{at}: `{cmd}` failed: {out}")
    for f in fails:
        print("FAIL", f)
    summary = ", ".join(f"{k or 'none'} {v}" for k, v in sorted(counts.items(), key=lambda kv: str(kv[0])))
    print(f"doc commands: {summary}; {len(fails)} problems")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
