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
| Share skills, rules, and hooks across projects | [Central registry](./concepts/central-registry.md) |
| Run work across repositories | [Initiatives](./concepts/initiatives.md) |
| Dispatch a card, a chat, or a quick task | [Dispatch work](./guides/dispatch-work.md) |
| Run the local API | [Local API](./operations/local-api.md) |
| Read the decision record | [ADR 0001](./adr/0001-additional-root-mounting-and-activity-event-bus.md) |
| Read the registry decision | [ADR 0002](./adr/0002-central-registry.md) |
| Read the initiative decision | [ADR 0003](./adr/0003-initiatives.md) |
| Read the worktree-per-card decision | [ADR 0004](./adr/0004-worktree-per-card-from-creation.md) |
| Read the card Git panel decision | [ADR 0005](./adr/0005-git-panel-per-card-worktree.md) |
| Read the IDE shell decision | [ADR 0006](./adr/0006-ide-shell.md) |
| Read the Chat IDE decision | [ADR 0007](./adr/0007-chat-ide.md) |
| Read the board, split, and terminal decision | [ADR 0008](./adr/0008-board-split-terminal.md) |
| Read the IDE integration decision | [ADR 0009](./adr/0009-ide-integration.md) |
| Check IDE feature parity | [IDE parity matrix](./ide-parity-matrix.md) |
| Look up the activity stream | [HTTP activity reference](./reference/http-activity.md) |
| Look up the CLI arguments of a run | [CLI spawn reference](./reference/cli-spawn.md) |

## How the docs are organized

1. **Start here** — install, first project, first run.
2. **Concepts** — additional roots, activity, permissions, central registry.
3. **Guides** — [dispatch a card, a chat, or a quick task](./guides/dispatch-work.md).
4. **Operations** — [local API](./operations/local-api.md), storage, security.
5. **Reference** — HTTP/SSE contracts.
6. **ADR** — architecture decisions.

Runtime truth wins: generated contracts and the code win over a guide when they disagree.

## What Phase 0 adds

- Additional roots from `.code/project.toml` are mounted into every Card, Chat, and Quick task dispatch, including Mission Control and queued requests.
- Mounted roots are read-only unless the project sets `read_only=false`.
- `GET /api/events/activity` is an append-only event bus with monotonic ids, resume, and heartbeats.

## What Phase 1 adds

- Git registries layered Organization, User, and Workspace, plus local Project overrides, resolve by slug.
- `.code/registry.lock` pins url, ref, and commit. Sync previews incoming commits, a grouped diff, and the lockfile.
- Executable items from a registry stay untrusted until a person approves them.
- Materialize writes `.claude/`, `.cursor/rules/*.mdc`, and a marked `AGENTS.md` section.

## What Phase 2 adds

- Workspaces group projects. Initiatives draft a shared contract, wait for approval, then run child cards in waves.
- Mission Control groups those child runs and counts the initiative as one item.
