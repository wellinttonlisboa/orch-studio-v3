# ADR 0004 — Worktree per card from creation

## Status

Accepted

## Context

Until now a card received a lazy worktree spec at creation, and the folder itself appeared only when the card reached Implement. Specify, Plan, and Tasks therefore ran in the project folder. Cards created from the board, New request, Mission Control, and Initiative children did not share one path.

Phase A of the IDE package gives every card its own git worktree and branch from Specify.

## Decision

### One folder from Specify

Creating a card assigns a short human id (`SP-131` from the project name), a branch `card/<short-id>-<slug>`, and the folder `.code/worktrees/card-<short-id>`. The same provision runs for board cards, New request cards, queued cards, CLI `cs board add`, and Initiative child cards.

**Worktree on create** lives in `.code/project.toml` `[worktree] on_create` and defaults to on. The board header shows the chip. When the setting is off, the spec is still stored and the folder is made the next time the card is opened.

Existing cards without a folder receive one lazily on the next open.

### Copy-on-write of heavy folders

`[worktree] copy_on_write` defaults to off. When it is on, `node_modules` and `target` are cloned into the new worktree with APFS `cp -c` on macOS and `cp --reflink=auto` elsewhere. Those clones share disk blocks until a file changes. Turning the setting on can still fill the disk if both copies later diverge, and a filesystem without reflink falls back to a full copy.

### Ask before removal

When the card branch is already in the base, or the card reaches Done, the app records a Needs you item and asks **Remove worktree card/...** with Keep and Remove. The folder is never deleted on its own. A dirty worktree refuses Remove unless the person confirms the destructive action (`force`).

### Surfaces

HTTP: settings, statuses, create, remove, asks, and the Keep/Remove answer. CLI: `cs card worktree status|create|remove`. The activity bus publishes `worktree_changed`. Additional roots from Phase 0 still mount on every card run, including runs whose working directory is the card worktree. A root stays read-only unless `read_only=false`.

## Consequences

Each open card uses a second checkout. Disk grows with the number of cards until a person confirms removal. Short ids are stored on the board so display, branch, and folder stay stable.
