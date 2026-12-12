"""Runs the MCP session shown in v4: python3 mcp_run.py <dir with pump_*.gp> [glidepane binary]."""
import json, subprocess, sys, shutil, base64
d = sys.argv[1]; binp = sys.argv[2] if len(sys.argv) > 2 else "glidepane"
shutil.copy(f"{d}/pump_bad.gp", f"{d}/pump.gp")
p = subprocess.Popen([binp, "mcp", "--allow-dir", d], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
n = [0]; log = []
def rpc(method, params=None):
    n[0] += 1
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}) + "\n"); p.stdin.flush()
    return json.loads(p.stdout.readline())
def tool(name, args={}):
    r = rpc("tools/call", {"name": name, "arguments": args})["result"]
    s = r.get("structuredContent")
    if s is None:
        s = [c.get("text", "<image>") for c in r["content"]]
    log.append({"tool": name, "args": args, "error": r.get("isError", False), "result": s})
    return r
rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "promo", "version": "1"}})
tools = rpc("tools/list")["result"]["tools"]
log.append({"tools": [t["name"] for t in tools]})
tool("load", {"path": "pump.gp"}); tool("lint")
shutil.copy(f"{d}/pump_fixed.gp", f"{d}/pump.gp")
tool("load", {"path": "pump.gp"}); tool("lint")
tool("click", {"x": 46, "y": 122}); tool("get", {"name": "running"})
r = tool("screenshot")
for c in r["content"]:
    if c["type"] == "image": open(f"{d}/pump_shot.png", "wb").write(base64.b64decode(c["data"]))
p.stdin.close(); p.wait()
json.dump(log, open(f"{d}/mcp_log.json", "w"), indent=1)
