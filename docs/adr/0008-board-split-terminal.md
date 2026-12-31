# ADR 0008 — Board, split panes, Chat | Terminal, inline review, and file tree

## Status

Accepted

## Context

Phase C2 left the board on the old stage columns, Chat | Terminal opening the bottom terminal, a static review note, and a Files tab that listed only changed files. Phase D of the approved IDE package matches mockups 03 and 09.

## Decision

### Board

The board opens as the editor tab `Board · <project>`. Columns are only the Compozy five, in order: Needs you, Working, Waiting, In review, Done. Those tokens and column variants live in the board feature slice. `presentation/components/ui` stays on the C2 catalog baseline, and a Vitest guard fails when that tree changes. The five columns share the editor width; the row scrolls only when the pane is narrower than the minimum column width. The backend derives `board_column` in `project_board_column`. Needs you wins over running work and over an open pull request. Waiting wins over an open pull request. A merged pull request does not make a card Done while Homolog or Production is pending. An idle unfinished card stays in Waiting. The development stage is a chip on the card. List | Kanban, Worktree on create, All agents, and New card sit in the header. Search, Mine, labels, WIP, size, and base branch stay reachable in the filter and create popovers.

Drag and drop is allowed only when a domain transition can change the column: a waiting Implement or Tasks card, or a Needs you card whose reason is a human gate or a failed run, may move to Working and start a run.

### Split panes

The editor area splits right or down with `react-resizable-panels`. Any tab can move to the secondary pane. The layout is persisted per card in `code-studio-editor-split`.

### Chat | Terminal

The Agent tab header switches between the C2 transcript and a real PTY. The header shows the shell name and the relative worktree path `.code/worktrees/card-<id> (<branch>)`. The sidecar opens a login shell in the card worktree. A split diff pane shows one file: name, `+N −N`, Unified, and `@pierre/diffs`. Additional roots that are read-only are mounted beside that worktree. The screen uses xterm.js with fit, search, web-links, and WebGL. Terminals of a card are closed when the card tab closes.

### Inline review

A note anchored to a diff line is stored in `card_review_notes` (schema version 22) and queued on the card follow-up list with `path:line` context. While composing, the card shows a wrapping textarea. After saving, it shows the note text and **Send to Agent**. Notes can be resolved.

### Files

The Files tab shows the worktree tree with git decorations. Opening a file uses a read-only Shiki viewer. Selecting a diff file reveals it in the tree.

## Consequences

Existing journey routes, the bottom terminal, and Playwright specs stay valid. Board specs now look for the Compozy columns. Phase E still owns remaining empty states and light/dark polish.
