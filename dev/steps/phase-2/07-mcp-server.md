# 07 — MCP server

**Goal:** An agent can load a `.gp` screen, set values, send input and get a
screenshot or scene dump back, headless.

**Read:** 06's dump API; the Ekran repository's MCP server for the shape
(reuse its approach, not its code, unless the licence allows).

**Do**
- `glidepane mcp` over stdio: tools load, set, get, pointer, key, frame(at),
  screenshot, dump, lint. Paths limited to folders the caller allows; no
  network.
- The same functions from the CLI.
- Tests drive every tool through the protocol.

**Done when:** check clean; a scripted MCP session builds and checks a
screen end to end in CI.
**Out of scope:** remote transport, authentication.
