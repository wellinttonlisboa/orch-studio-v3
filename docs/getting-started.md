# Getting started

Code Studio is a local studio for coding agent CLIs. The desktop app starts a sidecar HTTP API. The same API serves the command line.

## Prerequisites

- Rust 1.100.1
- Node.js 22+ and pnpm
- At least one agent CLI on `PATH` (Claude Code, Codex, Grok Build / `cursor-agent`, …)

## Run the API

```bash
cargo build -p code-cli
./target/debug/cs serve --bind 127.0.0.1:9470 --allow-origin http://127.0.0.1:5173
```

Every call except health needs the session token or a paired device token.

## Open a project

Register a folder, prepare `.code/` when the project is new, and open the board. Dispatch a card, a chat, or a quick task from Mission Control or the project.

## Next

- [Additional roots](./concepts/additional-roots.md)
- [Activity event bus](./concepts/activity-event-bus.md)
