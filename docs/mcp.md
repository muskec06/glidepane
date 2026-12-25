# The `glidepane` command and MCP server

One binary. The command and the MCP server run the same tools
(`crates/glidepane/src/session.rs`); results are JSON on stdout, logs on
stderr.

## Command

```
glidepane check FILE [--screen S] [--theme T] [--strings L] [--at MS] [--display WxH]   load errors and lints; exit 1 if any
glidepane lint FILE [...]                                   lints; exit 1 if any
glidepane dump FILE [...]                                   scene dump (docs/ui-language-v0.md §13)
glidepane render FILE --png OUT [...] [--scale K]           PNG at time MS (default 1000)
glidepane fmt FILE... [--check]                             one layout for .gp files (whitespace only)
glidepane mcp [--allow-dir DIR]...                          MCP server on stdio
```

A command reads only the folder of FILE (and below it).

## MCP server

`glidepane mcp --allow-dir DIR` speaks MCP (JSON-RPC 2.0, one message per
line) on stdin/stdout, protocol versions 2025-06-18, 2025-03-26 and
2024-11-05. Without `--allow-dir` the allowed folder is the current one.
For Claude Code, for example:

```
claude mcp add glidepane -- glidepane mcp --allow-dir /path/to/screens
```

| Tool | Arguments | Returns |
| --- | --- | --- |
| `load` | `path` (.gp, relative to the first allowed folder), `screen`, `theme`, `strings`, `display` ([w, h] for a `size: fill` screen), `scale` | screens, size (screen units), scale, themes, values; or errors with file, line, column, hint |
| `show` | `screen`, `transition` (none, fade, slide, push, pop), `ms` | values |
| `theme` | `name`, `ms` | the theme |
| `strings` | `name` | the strings table (translation) |
| `set` / `get` | `name`, `value` (JSON; `"#rrggbb"` for a colour) | the value |
| `pointer` | `x`, `y`, `down` | events sent, values |
| `click` | `x`, `y` | events sent, values |
| `key` | `key` (Tab, Enter, Space, arrows, a character, Ctrl+A ...) | events sent, values |
| `frame` | `at` or `advance` (ms) | the time; motions run on this clock |
| `screenshot` | — | PNG image and its size |
| `dump` | — | the scene dump |
| `lint` | — | `ok` and the lints |
| `image` | `name`, `path` (PNG or JPEG in an allowed folder) | the image's size; `image "@name"` elements show it |

A loaded screen is run for 1000 ms so its enter motions settle. Time moves
only with `frame`.

## Limits

- Files are read only inside the allowed folders; `load` takes `.gp` files
  only; a `use` that leaves the folders is a load error
  (the kit built into the binary, `use "@kit"`, is always there). URLs are refused;
  nothing is fetched from the network.
- One session per server process, one request at a time.
- Not in v0: remote transport, authentication, windows (the server is
  headless).

## Measured

Release binary 4.9 MB (4 908 704 bytes); `check` of the kit gallery 8.1 ms,
`render` 27 ms, an MCP session (initialize, load, lint, click, screenshot,
dump) 28 ms from process start to exit, median (Xeon 2.1 GHz,
results/2026-12-11-glidepane-cli-x86_64.json).
