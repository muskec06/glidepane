#!/usr/bin/env python3
"""Feeds examples/board/sysmon.gp with this machine's load, memory,
temperature and network, one JSON line a second, for `glidepane run --stdin`:

    python3 examples/board/sysmon.py | sudo glidepane run examples/board/sysmon.gp --stdin

Reads only /proc and /sys (Linux). --count N stops after N lines,
--interval S sets the period (default 1 s).
"""
import argparse
import glob
import json
import os
import socket
import sys
import time

HISTORY = 60


def cpu_times():
    """(busy, total) jiffies per CPU line of /proc/stat; the first is all CPUs."""
    out = []
    with open("/proc/stat") as f:
        for line in f:
            if not line.startswith("cpu"):
                break
            v = [int(x) for x in line.split()[1:]]
            idle = v[3] + (v[4] if len(v) > 4 else 0)
            out.append((sum(v) - idle, sum(v)))
    return out


def memory():
    m = {}
    with open("/proc/meminfo") as f:
        for line in f:
            k, v = line.split(":", 1)
            m[k] = int(v.split()[0])
    total = m.get("MemTotal", 1)
    used = total - m.get("MemAvailable", m.get("MemFree", 0))
    return used / total, used / 1048576, total / 1048576


def temperature():
    """The hottest thermal zone in °C, or -1 when the machine reports none."""
    best = -1.0
    for p in glob.glob("/sys/class/thermal/thermal_zone*/temp"):
        try:
            with open(p) as f:
                best = max(best, int(f.read()) / 1000)
        except (OSError, ValueError):
            pass
    return best


def network():
    """Bytes received and sent on all interfaces but loopback."""
    rx = tx = 0
    with open("/proc/net/dev") as f:
        for line in f.readlines()[2:]:
            name, data = line.split(":", 1)
            if name.strip() == "lo":
                continue
            v = data.split()
            rx += int(v[0])
            tx += int(v[8])
    return rx, tx


def uptime():
    with open("/proc/uptime") as f:
        s = int(float(f.read().split()[0]))
    d, s = divmod(s, 86400)
    h, s = divmod(s, 3600)
    return (f"{d} d " if d else "") + f"{h} h {s // 60:02d} min"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=0)
    ap.add_argument("--interval", type=float, default=1.0)
    a = ap.parse_args()
    host = socket.gethostname()
    cores = os.cpu_count() or 1
    history = []
    prev, net, t0 = cpu_times(), network(), time.monotonic()
    n = 0
    while a.count == 0 or n < a.count:
        time.sleep(a.interval)
        now, net2, t1 = cpu_times(), network(), time.monotonic()
        loads = [(b2 - b1) / max(t2 - t1, 1) for (b1, t1), (b2, t2) in zip(prev, now)]
        dt = max(t1 - t0, 1e-3)
        prev, t0 = now, t1
        history = (history + [loads[0]])[-HISTORY:]
        mem, used, total = memory()
        rx, tx = ((net2[0] - net[0]) / dt, (net2[1] - net[1]) / dt)
        net = net2
        values = {
            "host": host,
            "uptime": uptime(),
            "cores": cores,
            "cpu": loads[0],
            "per_core": loads[1:][:8],
            "history": history,
            "mem": mem,
            "mem_text": f"{used:.1f} of {total:.1f} GB",
            "temp": temperature(),
            "rx": rx / 1024,
            "tx": tx / 1024,
        }
        print(json.dumps({"set": values}), flush=True)
        n += 1


if __name__ == "__main__":
    try:
        main()
    except (BrokenPipeError, KeyboardInterrupt):
        sys.exit(0)
