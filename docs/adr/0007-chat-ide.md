# ADR 0007 — Chat IDE

## Status

Accepted

## Context

Phase C hosted the existing card journey in the Agent tab. Phase C2 of the approved IDE package replaces that tab with the Chat IDE in mockup 08. The card journey, Needs you, and the existing terminal stay reachable.

## Decision

### View

`/board/$cardId?view=chat` is the Agent tab. `/board/$cardId` and `?tab=` keep the card journey so refine, spec, plan, tasks, live, review, and rollout stay intact.

### Transcript

The transcript follows the live run of the card through the existing provider event stream. Rows are virtualized with `@tanstack/react-virtual`. Agent markdown uses `streamdown` and `remark-gfm`. Inline diffs use `@pierre/diffs` and Shiki, and keep the hunk line numbers the CLI told.

Thinking is collapsed by default. Read & Search groups file reads and searches. Edit and Bash cards show the path or command, the duration, and the result.

The execution plan uses the card tasks that the right sidebar already shows. When a card has no tasks, the agent plan is shown.

### Approval

The amber approval card answers the same `AgentRequest` as Needs you, through `POST /api/projects/{id}/runs/{run_id}/items/{item_id}/answer`. Answering in either place resolves the other through the activity bus and the followed run. A Needs you item for that request opens `/board/$cardId?view=chat&focus=approval`. `/board/$cardId` still opens the card journey.

### Composer

The composer stays at the bottom of the Agent tab. The transcript fills the space above it and scrolls. Each row keeps the height it measures, with the same gap as the mockup. While the run is live, the streaming line follows the last item in that scroll. The composer queues a follow-up while the agent runs. Follow-ups live in `card_follow_ups` (schema version 21) and go in order when the run ends, after the next card tasks if those still run. `@` lists worktree files with git badges and AdditionalRoot mounts, and an inserted mention is an inline chip. `/` lists `/review`, `/commit`, `/test`, and skills. The model picker is cmdk, never a native select.

Chat | Terminal stays in the header. Terminal opens the existing bottom terminal. The PTY split is Phase D.

## Consequences

A person can follow a card agent without leaving the IDE shell. Existing journey routes and Playwright specs stay valid. Screenshots of mockup 08 use seeded run output; production reads the real provider stream.
