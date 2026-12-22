# Security

## Reporting a vulnerability

Please report it privately: on GitHub, **Security → Report a vulnerability**
in this repository. Do not open a public issue for it. You get an answer
within a week; a fix and an advisory follow once the problem is confirmed.

## What counts

Glidepane reads screen files (`.gp`) and images that may come from someone
else, for example from an AI agent through the MCP server. A screen file is
data: it cannot run programs, open the network or read files outside the
folders it is allowed: the `--allow-dir` folders of the MCP server, or else
the folder of the screen file. Each of these is a vulnerability:

- a screen file or image that reads or writes outside those folders;
- a screen file or image that crashes the process, hangs it or makes it use
  memory without bound, past the limits of the
  [language reference](docs/ui-language-v0.md) §9;
- anything in `glidepane run` that gives a screen more than drawing and
  reading input.

## Versions

Only the latest release gets fixes.
