# ADR 0001 — Additional root mounting and the activity event bus

## Status

Accepted

## Context

Code Studio already stored additional workspace roots in `.code/project.toml`, but headless agent runs never received them. Mission Control, Overview, and the Inbox followed agents at work through `GET /api/events/activity`, which polled an in-memory list every two seconds and could not resume after a disconnect.

Phase 0 of the multi-project roadmap needs both foundations: agents must see extra folders, and the UI must follow live work from an append-only stream.

## Decision

### Mount additional roots at spawn

Every Card, Chat, and Quick task dispatch — including Mission Control and queued requests — loads the project's additional roots in `CliAgentRunExecutor` before `HeadlessInvocation` is built.

- Claude Code receives `--add-dir <path>` for each root.
- Grok Build / `cursor-agent` receives the same `--add-dir` flag, which that CLI supports.
- A root is read-only unless `read_only=false`. A missing field defaults to read-only.
- Claude denies `Edit` on each read-only root. Workspace-write runs keep the existing sandbox.
- Grok Build has no per-directory write deny. The prompt names read-only roots, and a workspace-write run that mounts one also enables the sandbox.
- The app does not write into a secondary root by default.

### Replace activity polling with an event bus

`GET /api/events/activity` no longer polls every two seconds.

- Events are append-only with a monotonic `event_id`.
- Recent events are stored in `code-studio.db` and bounded.
- The bus publishes on run start, needs-you, run finish, and queue changes.
- Clients resume with `Last-Event-ID` or `?after=`.
- Heartbeats are SSE comments.
- The broadcast is bounded; a lagged subscriber reconnects and catches up from the log.

## Consequences

- Agents can read extra folders without a new screen.
- Read-only is the default for every mounted root.
- Mission Control, Overview, and the Inbox share one resumable stream.
- Other CLIs still learn about extra roots from the prompt until they grow an equivalent flag.

## Alternatives rejected

- Polling the working-agent list on the client: still races and cannot resume.
- Mounting roots only for Claude: Grok Build already supports `--add-dir`.
- Making additional roots writable by default: a secondary folder is a reference until a person says otherwise.
