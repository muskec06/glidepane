#!/usr/bin/env python3
"""phase-2/05: hot reload in a real window. Run under Xvfb:

    xvfb-run -a -s "-screen 0 1024x768x24" python3 scripts/window_reload_test.py [--bin PATH] [--out FILE]

Copies examples/ui/controls.gp and the kit files to a temporary folder,
starts `dashboard --gp <copy>/controls.gp`, clicks Start, edits the file
(reload keeps the click count), breaks it (the old UI stays and still takes
clicks), fixes it, and edits a used kit file. Prints one JSON line.
"""
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import window_input_test as wit  # noqa: E402

ROOT = wit.ROOT


def edit(path, old, new):
    text = path.read_text()
    assert old in text, old
    path.write_text(text.replace(old, new, 1))


def main():
    binary = wit.arg("--bin", str(ROOT / "target/release/examples/dashboard"))
    checks = []

    def check(name, ok):
        checks.append({"check": name, "passed": bool(ok)})

    tmp = Path(tempfile.mkdtemp(prefix="glidepane-reload-"))
    kit = ROOT / "crates/glidepane/kit"
    shutil.copy(kit / "theme.gp", tmp)
    (tmp / "kit").mkdir()
    for f in ("input.gp", "display.gp", "overlay.gp"):
        shutil.copy(kit / f, tmp / "kit" / f)
    # the screen uses the kit files beside it, so that kit edits reload
    s = (ROOT / "examples/ui/controls.gp").read_text()
    (tmp / "controls.gp").write_text(s.replace('"@kit/theme.gp"', '"theme.gp"').replace('"@kit/', '"kit/'))
    gp = tmp / "controls.gp"
    wit.GP = gp
    reloaded = []

    def is_reload(v):
        if "reload" in v:
            reloaded.append(v["reload"]["ms"])
            return True
        return False

    a = wit.App(binary, "Controls", "clicks")
    try:
        def start():
            a.move(70, 40)
            wit.xdo("click", "1")

        start()
        check("click before reload", a.expect({"clicks": "1"}))
        edit(gp, 'label: "Start"', 'label: "Go"')
        check("edit reloads", a.expect(is_reload, 5))
        start()
        check("value kept, handler runs", a.expect({"clicks": "2"}))
        edit(gp, "Button { at: 20, 20;", "Button { at: (20, 20;")
        time.sleep(1.0)
        start()
        check("broken file: old UI still runs", a.expect({"clicks": "3"}))
        edit(gp, "Button { at: (20, 20;", "Button { at: 20, 20;")
        check("fixed file reloads", a.expect(is_reload, 5))
        edit(tmp / "kit/input.gp", "size: large ? 176 : 112", "size: large ? 176 : 120")
        check("kit edit reloads", a.expect(is_reload, 5))
        start()
        check("still counting", a.expect({"clicks": "4"}))
    finally:
        a.close()
        shutil.rmtree(tmp, ignore_errors=True)

    ok = all(c["passed"] for c in checks)
    text = json.dumps({"passed": ok, "checks": checks, "reload_ms": reloaded})
    print(text)
    if "--out" in sys.argv:
        Path(wit.arg("--out", "")).write_text(text + "\n")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
