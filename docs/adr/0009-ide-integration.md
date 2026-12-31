# ADR 0009 — IDE integration, empty states, and light/dark polish

## Status

Accepted

## Context

Phases A–D delivered the worktree, Git panel, IDE shell, Chat IDE, Compozy board, split panes, terminal, and file tree. The remaining work is to host every pre-IDE screen in that shell, finish empty states, match the dark mockup, and keep i18n, keyboard, and performance complete.

## Decision

### Tabs

Mission Control, Needs you, Registry, and Initiatives open as editor tabs from the rail, overflow, `⌘K`, and deep links. `/initiatives` lists initiatives; `/initiatives/$initiativeId` stays the detail page. Open tabs persist in `code-studio-shell-tabs` and restore on relaunch. Existing Needs you rail jumps stay in place so current journeys keep working.

### Empty states

New surfaces use the PR #43 pattern: a solid border, a centered icon, and equal action tiles when an action exists. Board columns keep the Compozy empty copy.

### Theme

Light stays the default. Dark uses the approved mockup palette (`#0f1117` canvas, `#151821` surface, `#7c6aff` accent). Chat IDE cards, the Git diff viewer, and the xterm screen follow the same tokens. Settings still offers light, dark, and system.

### Keyboard, i18n, performance

`⌘K`, `⌘N`, `⌥⌘1/2/3`, `⌘W`, `⌘\`, `⌃\``, `⌘B`, and `⌥⌘B` are listed in the command palette and Settings. Pipeline and Chat IDE durations use `Intl`. The sidebar and transcript stay virtualized; a Playwright smoke covers 5,000 cards and 2,000 events.

## Consequences

Every pre-IDE feature remains reachable. The parity matrix lives in `docs/ide-parity-matrix.md`. Later work can hide a tab without removing the route.
