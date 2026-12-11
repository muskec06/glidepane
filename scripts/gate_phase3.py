#!/usr/bin/env python3
"""Phase 3 gate (dev/steps/phase-3/07-gate.md).

Gate (must hold, exit 1 otherwise):
1. The workspace tests pass (skip with --no-tests).
2. DRM/KMS: scripts/kms_test.py passes (scanout equals the headless render in
   four rotations, a missing mode is refused, frames paced by vblank).
3. Touch and keys: scripts/touch_test.py passes (virtual devices, uinput).
4. The release binary builds on this machine's architecture (CI: x86_64 and
   arm64) and the Yocto crate list matches Cargo.lock.
Targets (reported for the user's decision, they do not fail the gate),
PROJECT.md section 7 and the phase-3 board numbers:
- release binary under 10 MB; first frame under 150 ms (here: process start
  to the first frame on the display);
- dashboard frame time (kit_bench, damage-only CPU render);
- board numbers from results/*-device-*.json (phase-3/06), if any.
2 and 3 need root, /dev/dri (e.g. vkms) and /dev/uinput; run as a user with
password-less sudo, or as root. Usage:
  python3 scripts/gate_phase3.py [--no-tests] [--out gate.json]
"""
import glob, json, os, platform, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SUDO = [] if os.geteuid() == 0 else ["sudo", "-n"]
BIN = os.path.join(ROOT, "target/release/glidepane")
BENCH = os.path.join(ROOT, "target/release/examples/kit_bench")


def sh(cmd, **kw):
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def tail(r):
    return (r.stdout + r.stderr).strip()[-400:]


def load(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def main():
    args = sys.argv[1:]
    tmp = os.path.join(ROOT, "target/gate3")
    os.makedirs(tmp, exist_ok=True)
    rows, hard = [], []

    def row(kind, name, ok, numbers):
        status = ("met" if ok else "NOT MET") if ok is not None else "not measured"
        rows.append({"kind": kind, "name": name, "status": status, "numbers": numbers})
        if kind == "gate":
            hard.append(bool(ok))

    b = sh(["cargo", "build", "--release", "--locked", "-q", "-p", "glidepane", "--bin", "glidepane", "--example", "kit_bench"])
    row("gate", f"release binary builds ({platform.machine()})", b.returncode == 0, tail(b) if b.returncode else "")
    if b.returncode:
        return finish(rows, hard, args)

    if "--no-tests" in args:
        rows.append({"kind": "gate", "name": "workspace tests", "status": "not run", "numbers": "--no-tests"})
    else:
        r = sh(["cargo", "test", "--release", "--locked", "-q", "--workspace"])
        row("gate", "workspace tests", r.returncode == 0, tail(r) if r.returncode else "")

    kms_json = os.path.join(tmp, "kms.json")
    r = sh(SUDO + [sys.executable, "scripts/kms_test.py", "--out", kms_json], timeout=900)
    kms = load(kms_json) or {}
    row("gate", "DRM/KMS: scanout = render (4 rotations), mode check, vblank pacing", r.returncode == 0,
        {"driver": kms.get("driver"), "kitbench": kms.get("kitbench")} if r.returncode == 0 else tail(r))

    touch_json = os.path.join(tmp, "touch.json")
    r = sh(SUDO + [sys.executable, "scripts/touch_test.py", "--out", touch_json], timeout=600)
    touch = load(touch_json) or {}
    row("gate", "touch and keys through evdev (uinput)", r.returncode == 0,
        {k: v.get("ok") for k, v in touch.items() if isinstance(v, dict)} if r.returncode == 0 else tail(r))

    r = sh([sys.executable, "scripts/yocto_crates.py", "--check"])
    row("gate", "Yocto: crate list matches Cargo.lock (parse and fetch: yocto workflow)", r.returncode == 0, tail(r))

    size = os.path.getsize(BIN)
    row("target", "release binary under 10 MB (section 7)", size < 10 * 1024 * 1024, {"bytes": size})

    dev = (kms.get("device") if isinstance(kms, dict) else None)
    st_json = os.path.join(tmp, "startup.json")
    args_st = ["--bin", BIN, "--runs", "9", "--out", st_json] + (["--device", dev] if dev else [])
    r = sh(SUDO + [sys.executable, "scripts/startup.py"] + args_st, timeout=600)
    st = load(st_json) or {}
    ff = st.get("kms_first_frame")
    row("target", "first frame under 150 ms (process start to first KMS frame)",
        (ff["median_ms"] < 150) if isinstance(ff, dict) else None,
        {"kms_first_frame": ff, "render_gallery": st.get("render_gallery"), "device": dev} if st else tail(r))

    r = sh([BENCH, "--bench", "600"], timeout=600)
    fb = json.loads(r.stdout) if r.returncode == 0 else None
    if fb:
        for s in ("kit", "dashboard"):
            fb[s].pop("render_gpu", None)
    row("target", "dashboard frame time, CPU, damage-only (section 7: <= 2.6 ms median full frame)",
        (fb["dashboard"]["render_cpu"]["median_ms"] <= 2.6) if fb else None, fb or tail(r))

    boards = []
    for p in sorted(glob.glob(os.path.join(ROOT, "results/*-device-*.json"))):
        d = load(p) or {}
        k = d.get("kms") if isinstance(d.get("kms"), dict) else {}
        boards.append({"file": os.path.relpath(p, ROOT), "model": d.get("machine", {}).get("model"),
                       "first_frame": k.get("first_frame_from_process_start"),
                       "kit_interval": (k.get("kitbench") or {}).get("interval"),
                       "kms_error": k.get("error")})
    row("target", "board numbers (phase-3/06)", True if boards else None,
        boards or "not measured: phase-3/06 deferred by the user, no results/*-device-*.json yet")
    return finish(rows, hard, args)


def finish(rows, hard, args):
    out = {"step": "phase-3/07", "machine": f"{platform.machine()}, {os.cpu_count()} cpus",
           "gate": "passed" if hard and all(hard) else "FAILED", "rows": rows}
    for r in rows:
        print(f"{r['status']:13} {r['kind']:6} {r['name']}", file=sys.stderr)
    print(json.dumps(out))
    if "--out" in args:
        with open(args[args.index("--out") + 1], "w") as f:
            json.dump(out, f, indent=1)
            f.write("\n")
    return 0 if out["gate"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main())
