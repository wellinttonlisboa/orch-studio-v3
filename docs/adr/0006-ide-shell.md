# ADR 0006 — IDE shell

## Status

Accepted

## Context

Phases A and B gave every card a worktree and a Git panel. The desktop still used the old grouped sidebar, a separate top bar, and a status bar that did not show the card worktree. Phase C of the approved IDE package replaces that frame with the editor-style shell in mockups 01, 04, 05, 06, and 07.

## Decision

### Frame

The shell is a 38px title bar, a 44px rail, a resizable Workspaces & Cards sidebar, editor tabs, a 276px right inspector, and a 24px status bar. Light is the default theme. Dark uses the same layout with the dark mockup tokens.

The rail keeps six destinations: Workspace, Mission Control, Needs you, Board, Knowledge & Skills, and More, with Settings at the bottom. Knowledge stays on the rail and is never moved to overflow. Registry and Initiatives have entries in overflow and ⌘K. `/initiatives` redirects to Mission Control. Screens that left the rail keep their routes.

### Cards and pipeline

The left sidebar lists every project's cards, virtualized with `@tanstack/react-virtual`. Filters open a cmdk popover. The Stage pipeline is a read model: `GET /api/projects/{id}/cards/{card_id}/pipeline` projects the eight steps from `CardStage`, agent runs, and the homolog/production rollout. Homolog and Production are human gates (`HumanGate::HomologDeployValidate`, `ProductionDeploy`), not stored card stages.

### What this phase hosts

Center tabs open the existing board, card journey, Git workspace, and sessions. The right Git tab mounts the Phase B panel. The Chat IDE is Phase C2 ([ADR 0007](./0007-chat-ide.md)). Compozy board columns, split Chat|Diff, and the PTY terminal are Phase D.

New request on the title bar opens the IDE composer for Card, Chat, and Quick task. Mission Control keeps its own New request dialog so existing journeys stay intact.

## Consequences

A person can move between cards, git, and the pipeline without leaving the shell. Existing routes stay reachable. Later phases replace the hosted screens without changing the frame.
