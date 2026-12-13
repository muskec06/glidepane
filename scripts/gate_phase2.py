#!/usr/bin/env python3
"""Phase 2 gate (dev/steps/phase-2/09-gate.md).

Gate (must hold, exit 1 otherwise):
1. The workspace tests pass (skip with --no-tests).
2. Each of the 20 kit components has a snapshot test and an input test of the
   real component (display-only components: a test of their motion or state).
3. Every example screen is free of lints; the kit and guide screens in every
   theme.
4. A scripted MCP session passes: initialize, list tools, load, click, key,
   frame, screenshot (a PNG of the screen's size), lint, dump.
Targets (reported for the user's decision, they do not fail the gate):
- kit screen in a real window (needs DISPLAY, e.g. xvfb-run): frame time and
  peak memory, next to the dashboard in the same run and to Phase 1's numbers.
- hot reload of the kit gallery: p99 under one 60 Hz frame (16.7 ms).
Usage: python3 scripts/gate_phase2.py [--no-tests] [--out gate.json]
"""
import base64, json, os, re, struct, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TESTS = os.path.join(ROOT, "crates/glidepane/tests")
PHASE1 = "results/2026-12-09-animations-ci.json"
FRAME_MS = 1000 / 60
THEMES = ["dark", "light", "contrast"]

# component: (example file that uses it, snapshots, input test, what the test does)
KIT = {
    "Button": ("controls.gp", ["controls_rest", "controls_focus_toggle"], "buttons_count_clicks_and_disabled_ignores_them", "input"),
    "IconButton": ("controls.gp", ["controls_rest"], "buttons_count_clicks_and_disabled_ignores_them", "input"),
    "Toggle": ("controls.gp", ["controls_toggle_t060", "controls_hover_toggled"], "toggle_checkbox_radio_send_their_new_state", "input"),
    "Checkbox": ("controls.gp", ["controls_rest", "controls_hover_toggled"], "toggle_checkbox_radio_send_their_new_state", "input"),
    "Radio": ("controls.gp", ["controls_rest"], "toggle_checkbox_radio_send_their_new_state", "input"),
    "Slider": ("controls.gp", ["controls_slider_pressed", "controls_focus_slider"], "slider_follows_press_and_drag_outside_its_box", "input"),
    "TextField": ("controls.gp", ["fields_rest", "fields_typed_error", "fields_selected"], "text_field_typing_editing_submit", "input"),
    "Tooltip": ("overlays.gp", ["overlays_tooltip"], "tooltip_waits_500ms", "input"),
    "ProgressBar": ("display.gp", ["display_progress_t150", "display_busy_t2316"], "progress_eases_and_busy_loops", "display"),
    "Gauge": ("display.gp", ["display_rest", "display_hover_danger"], "card_lifts_on_hover_and_gauge_turns_danger", "display"),
    "Sparkline": ("display.gp", ["display_rest"], "rest_snapshot", "display"),
    "Badge": ("display.gp", ["display_rest"], "rest_snapshot", "display"),
    "Card": ("display.gp", ["display_hover_danger"], "card_lifts_on_hover_and_gauge_turns_danger", "input"),
    "Tabs": ("display.gp", ["display_tab1_focused"], "tabs_by_pointer_and_keys", "input"),
    "List": ("display.gp", ["display_list_two", "display_list_added_t100"], "list_follows_its_items_and_selects", "input"),
    "Dialog": ("overlays.gp", ["overlays_dialog", "overlays_dialog_t075"], "dialog_is_modal_and_confirms", "input"),
    "Toast": ("overlays.gp", ["overlays_toast_t125"], "toast_slides_in_and_dismisses", "input"),
    "Dropdown": ("overlays.gp", ["overlays_dropdown_open"], "dropdown_opens_over_its_clip_and_closes_outside", "input"),
    "ScrollView (scroll)": ("scrolling.gp", ["scroll_wheel_300"], "click_picks_and_wheel_scrolls_with_clamping", "input"),
    "PageStack (PageHeader)": ("scrolling.gp", ["pages_push_t150", "pages_pop_t150"], "page_stack_push_and_pop", "input"),
}


def sh(cmd, **kw):
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def build():
    r = sh(["cargo", "build", "--release", "--locked", "-q", "-p", "glidepane", "--bin", "glidepane",
            "--example", "dashboard", "--example", "reload_bench"])
    if r.returncode:
        sys.exit(r.stderr[-3000:])
    return os.path.join(ROOT, "target/release/glidepane")


def tests_source():
    return {f: open(os.path.join(TESTS, f)).read() for f in os.listdir(TESTS) if f.endswith(".rs")}


def check_kit():
    src = tests_source()
    rows, ok = [], True
    for comp, (gp, snaps, test, kind) in KIT.items():
        # the element or component the screen writes: `Tooltip` as `tip:`
        name = comp.split("(")[-1].rstrip(")") if "(" in comp else comp
        pat = r"\btip: \"" if name == "Tooltip" else r"\b%s \{" % name
        uses = re.search(pat,
                         open(os.path.join(ROOT, "examples/ui", gp)).read())
        snap_ok = all(os.path.exists(os.path.join(ROOT, "snapshots", s + ".png")) and
                      any(f'assert_snapshot("{s}"' in t for t in src.values()) for s in snaps)
        test_ok = any(re.search(r"fn %s\(" % test, t) for t in src.values())
        good = bool(uses) and snap_ok and test_ok
        ok &= good
        rows.append({"component": comp, "file": gp, "snapshots": snaps, "test": test, "kind": kind,
                     "ok": good})
    return ok, rows


def lint_all(bin_):
    files = sorted(f"examples/ui/{f}" for f in os.listdir(os.path.join(ROOT, "examples/ui")) if f.endswith(".gp"))
    files += sorted(f"examples/guide/{f}" for f in os.listdir(os.path.join(ROOT, "examples/guide"))
                    if f.endswith(".gp") and not f.endswith("-bad.gp"))
    bad, runs = [], 0
    for f in files:
        text = open(os.path.join(ROOT, f)).read()
        if "screen " not in text:
            continue  # theme or component library only
        first = json.loads(sh([bin_, "check", f]).stdout or "{}")
        screens = first.get("screens") or []
        if not screens:
            bad.append(f"{f}: {first.get('errors')}")
            continue
        # The kit screens in every theme; the others (Phase 1 screens, the
        # dashboard, the step-01 mock-ups) in their own theme (D-037).
        all_themes = f.startswith("examples/guide/") or f.endswith(("gallery.gp", "controls.gp", "display.gp",
                                                                      "overlays.gp", "scrolling.gp"))
        for s in screens:
            for t in (THEMES if all_themes else [None]):
                cmd = [bin_, "lint", f, "--screen", s] + (["--theme", t] if t else [])
                r = sh(cmd)
                runs += 1
                if r.returncode != 0:
                    bad.append(f"{f} {s} {t or ''}: {r.stdout.strip()[:300]}")
    return not bad, {"files": len(files), "lint_runs": runs, "failures": bad}


def png_size(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    return struct.unpack(">II", data[16:24])


def mcp_session(bin_):
    t0 = time.monotonic()
    p = subprocess.Popen([bin_, "mcp", "--allow-dir", os.path.join(ROOT, "examples")], cwd=ROOT,
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    n = [0]
    steps = []

    def req(method, params):
        n[0] += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params}) + "\n")
        p.stdin.flush()
        return json.loads(p.stdout.readline())

    def call(name, args, check=None):
        r = req("tools/call", {"name": name, "arguments": args}).get("result", {})
        text = next((c["text"] for c in r.get("content", []) if c.get("type") == "text"), "{}")
        try:
            v = json.loads(text)
        except ValueError:
            v = text
        good = not r.get("isError") and (check is None or check(v, r))
        steps.append({"tool": name, "ok": bool(good)})
        return v, r

    try:
        init = req("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                  "clientInfo": {"name": "gate", "version": "0"}})
        steps.append({"tool": "initialize", "ok": init.get("result", {}).get("protocolVersion") == "2025-06-18"})
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        tools = [t["name"] for t in req("tools/list", {}).get("result", {}).get("tools", [])]
        # the 12 tools of Phase 2 (later phases add more, e.g. `image` in phase-4/01i)
        phase2 = {"load", "show", "theme", "set", "get", "pointer", "click", "key", "frame", "screenshot", "dump", "lint"}
        steps.append({"tool": "tools/list", "ok": phase2 <= set(tools)})
        call("load", {"path": "guide/kit-input.gp"}, lambda v, r: v.get("size") == [440, 330])
        call("click", {"x": 40, "y": 92}, lambda v, r: v.get("values", {}).get("pump") is False)
        call("key", {"key": "Tab"})
        call("frame", {"advance": 300})
        call("theme", {"name": "light", "ms": 0})

        def shot(v, r):
            img = next((c for c in r.get("content", []) if c.get("type") == "image"), None)
            return img is not None and png_size(base64.b64decode(img["data"])) == (440, 330)
        call("screenshot", {}, shot)
        call("lint", {}, lambda v, r: v.get("ok") is True)
        call("dump", {}, lambda v, r: v.get("screen") == "KitInput")
        call("load", {"path": "../Cargo.toml"})
        steps[-1]["ok"] = not steps[-1]["ok"]  # must be refused
        steps[-1]["tool"] = "load outside the folder (refused)"
    finally:
        p.kill()
        p.wait()
    ms = round((time.monotonic() - t0) * 1000, 1)
    return all(s["ok"] for s in steps), {"steps": steps, "ms": ms, "tools": len(tools)}


def window_with_rss(screen):
    env = dict(os.environ, BENCH_FRAMES="600")
    proc = subprocess.Popen([os.path.join(ROOT, "target/release/examples/dashboard"), "--gp", screen], cwd=ROOT,
                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=env)
    out = proc.stdout.read().decode()
    _, status, ru = os.wait4(proc.pid, 0)
    line = next((l for l in out.splitlines() if '"mode":"window"' in l), None)
    if os.waitstatus_to_exitcode(status) != 0 or not line:
        return None
    r = json.loads(line)
    r["peak_rss_mb"] = round(ru.ru_maxrss / 1024.0, 1)
    return r


def main():
    args = sys.argv[1:]
    rows, hard = [], []

    def row(kind, name, status, numbers):
        rows.append({"kind": kind, "name": name, "status": status, "numbers": numbers})

    bin_ = build()
    if "--no-tests" in args:
        row("gate", "workspace tests", "not run", "--no-tests")
    else:
        r = sh(["cargo", "test", "--release", "--locked", "-q", "--workspace"])
        hard.append(r.returncode == 0)
        row("gate", "workspace tests", "met" if r.returncode == 0 else "NOT MET", r.stdout[-300:] if r.returncode else "")

    ok, kit = check_kit()
    hard.append(ok)
    row("gate", "20 kit components: snapshot + input/state test each", "met" if ok else "NOT MET",
        {"components": len(kit), "with_input_test": sum(k["kind"] == "input" for k in kit),
         "missing": [k["component"] for k in kit if not k["ok"]]})

    ok, lints = lint_all(bin_)
    hard.append(ok)
    row("gate", "examples free of lints (kit screens in 3 themes)", "met" if ok else "NOT MET", lints)

    ok, mcp = mcp_session(bin_)
    hard.append(ok)
    row("gate", "scripted MCP session", "met" if ok else "NOT MET", mcp)

    if os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY"):
        kitw = window_with_rss("examples/ui/kitbench.gp")
        dash = window_with_rss("examples/ui/dashboard.gp")
        p1 = json.load(open(os.path.join(ROOT, PHASE1))).get("summary", {}).get("glidepane", {})
        p1_rss = [a["peak_rss_mb"] for a in p1.values() if "peak_rss_mb" in a]
        if kitw and dash:
            met = kitw["frame_with_present"]["p99_ms"] < FRAME_MS and kitw["peak_rss_mb"] <= 1.5 * max(p1_rss or [0])
            row("target", "kit screen in a window: frame p99 < 16.7 ms, peak memory <= 1.5x Phase 1",
                "met" if met else "not met",
                {"kit": {"frame_p99_ms": kitw["frame_with_present"]["p99_ms"],
                         "frame_median_ms": kitw["frame_with_present"]["median_ms"],
                         "peak_rss_mb": kitw["peak_rss_mb"]},
                 "dashboard_same_run": {"frame_p99_ms": dash["frame_with_present"]["p99_ms"],
                                        "frame_median_ms": dash["frame_with_present"]["median_ms"],
                                        "peak_rss_mb": dash["peak_rss_mb"]},
                 "phase1_animations_peak_rss_mb": [min(p1_rss), max(p1_rss)] if p1_rss else None})
        else:
            row("target", "kit screen in a window", "not measured", "window run failed")
    else:
        row("target", "kit screen in a window", "not measured", "no DISPLAY (run under xvfb-run)")

    r = sh([os.path.join(ROOT, "target/release/examples/reload_bench"), "100"])
    try:
        rb = json.loads(r.stdout.strip().splitlines()[-1])
        gal = next(s for s in rb["screens"] if s["file"] == "gallery.gp")
        row("target", "hot reload of the kit gallery: p99 < 16.7 ms",
            "met" if gal["reload"]["p99_ms"] < FRAME_MS else "not met", gal["reload"])
    except (ValueError, StopIteration, KeyError, IndexError):
        row("target", "hot reload", "not measured", r.stderr[-300:])

    for r in rows:
        print(f"{r['kind']:6} {r['status']:12} {r['name']}")
    gate_ok = all(hard)
    print("PHASE 2 GATE:", "PASSED" if gate_ok else "FAILED")
    if "--out" in args:
        with open(args[args.index("--out") + 1], "w") as f:
            json.dump({"gate": "phase-2", "passed": gate_ok, "machine": os.uname().machine, "rows": rows,
                       "kit": kit}, f, indent=1)
    sys.exit(0 if gate_ok else 1)


if __name__ == "__main__":
    main()
