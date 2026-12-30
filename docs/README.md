# Code Studio documentation

Code Studio runs the agent CLIs you already use — Claude Code, Codex, Grok Build, Gemini, and others — as durable work on this machine. These pages describe what ships today.

This documentation starts in the same shape as a control-plane manual: pick a path, read the concept, then look up the contract.

## Choose your path

| Goal | Start here |
| --- | --- |
| Run the app for the first time | [Getting started](./getting-started.md) |
| Understand how the docs are organized | [How to use these docs](./how-to-use-these-docs.md) |
| Mount extra folders for an agent | [Additional roots](./concepts/additional-roots.md) |
| Understand run permissions | [Permissions](./concepts/permissions.md) |
| Follow live work without polling | [Activity event bus](./concepts/activity-event-bus.md) |
| Dispatch a card, a chat, or a quick task | [Dispatch work](./guides/dispatch-work.md) |
| Run the local API | [Local API](./operations/local-api.md) |
| Read the decision record | [ADR 0001](./adr/0001-additional-root-mounting-and-activity-event-bus.md) |
| Look up the activity stream | [HTTP activity reference](./reference/http-activity.md) |
| Look up the CLI arguments of a run | [CLI spawn reference](./reference/cli-spawn.md) |

## How the docs are organized

1. **Start here** — install, first project, first run.
2. **Concepts** — additional roots, activity, permissions.
3. **Guides** — [dispatch a card, a chat, or a quick task](./guides/dispatch-work.md).
4. **Operations** — [local API](./operations/local-api.md), storage, security.
5. **Reference** — HTTP/SSE contracts.
6. **ADR** — architecture decisions.

Runtime truth wins: generated contracts and the code win over a guide when they disagree.

## What Phase 0 adds

- Additional roots from `.code/project.toml` are mounted into every Card, Chat, and Quick task dispatch, including Mission Control and queued requests.
- Mounted roots are read-only unless the project sets `read_only=false`.
- `GET /api/events/activity` is an append-only event bus with monotonic ids, resume, and heartbeats.
