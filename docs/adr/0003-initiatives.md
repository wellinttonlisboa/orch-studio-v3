# ADR 0003 — Initiatives

## Status

Accepted

## Context

Some work crosses repositories: a shared contract, a producer, and consumers. Doing that as separate cards loses the approval gate, the wave order, and a single rollback.

Phase 2 adds Initiatives. A workspace groups projects. An initiative drafts a shared contract, waits for a person, then runs one child card per repository in waves.

## Decision

### Workspace

A workspace is a named membership list, stored in `workspaces.json` in the configuration folder. HTTP lives at `/api/project-workspaces` so folder init can keep `/api/workspaces`. `cs workspace` creates, lists, shows, and updates membership.

### Contract before code

Creating an initiative starts a planning agent. The contract (OpenAPI, Avro, types) and the checks appear in Needs you. No child card starts until Approve contract. Request changes sends feedback back to the planner.

### Waves and mounts

The execution plan is a DAG, producer first. Each member repository gets a real board card and its own worktree. A consumer mounts the producer worktree read-only through AdditionalRoot (`--add-dir`).

### Changeset and rollback

Each finished child opens a local Draft PR label. Merge stays manual and ordered. Stop all keeps worktrees and Draft PRs. Cancel asks for confirmation, then a saga closes Draft PRs and removes worktrees, branches, and cards.

### Surfaces

Mission Control groups child runs under the initiative and counts the initiative as one item. The New request composer gains the Initiative work type and a multi-project picker. Initiative pages open from Mission Control. There is no new rail item.

## Consequences

- `cs initiative` and `/api/initiatives` share the same use cases.
- Activity publishes `initiative_changed` on the event bus.
- Local Draft PR labels stand in when the repository has no GitHub remote.
