# IDE parity matrix

Every feature of the pre-IDE app, where it lives in the IDE shell, and the spec that covers it.

The shell has no editor tabs. Overview, Board, Needs you, Mission Control, Registry, Initiatives, and Docs open as pages. A selected card stays beside the workspace list as a stacked slide-over. Esc closes the top panel. Title-bar back and forward, and ⌘[ / ⌘], walk history. The open panel restores on relaunch.

| Feature | Where it lives now | Spec |
| --- | --- | --- |
| Overview | Rail Overview (`/`) | `core-journeys`, `parity-overflow-and-cmdk` |
| Workspaces | Rail Workspaces (`/workspaces`) and the left tree | `shell-v3-f1`, `ide-perf-smoke` |
| Board | Rail Board (`/board`) | `kanban-v2-journey`, `parity-terminal-split` |
| Card journey | `/board/$cardId` stacked over the card list | `core-journeys`, `refinement-qa-journey`, `shell-v3-f1` |
| New request Card / Chat / Quick task | Sidebar compose, `⌘N`, `⌥⌘1/2/3` | `mission-control`, `parity-chat-ide` |
| Needs you | First rail button (existing jump), overflow, `⌘K`, page `/needs-you` | `needs-you-nav`, `ide-tabs-integration` |
| Mission Control | Rail page `/mission-control` | `mission-control`, `ide-tabs-integration` |
| Registry | Overflow, `⌘K`, page `/registry` | `registry`, `ide-tabs-integration` |
| Initiatives | Overflow, `⌘K`, page `/initiatives` and `/initiatives/$id` | `initiatives`, `ide-tabs-integration` |
| Knowledge, local embeddings, PDF/Word | Rail Docs (`/knowledge`) | `parity-knowledge-ingestion` |
| Git | `/git` stacked panel and `/changes` project view | `parity-git-panel` |
| Doctor / Health | Overflow and `⌘K` (`/doctor`) | `needs-you-nav`, `parity-overflow-and-cmdk` |
| Stage hooks | Settings → Stage hooks | `parity-i18n-and-settings` |
| Devices | Settings → Devices & notifications | `parity-i18n-and-settings` |
| Vault | Overflow (`/vault`) | `parity-overflow-and-cmdk` |
| Sprints | Overflow (`/sprints`) | `parity-overflow-and-cmdk` |
| Quality | Overflow (`/quality`) | `parity-overflow-and-cmdk` |
| Journal | Overflow (`/journal`) | `terminal-journal` |
| Skills | Overflow (`/skills`) and Docs rail | `parity-overflow-and-cmdk` |
| MCP | Overflow (`/mcp`) | `parity-overflow-and-cmdk` |
| Agents | Overflow (`/agents`) | `parity-overflow-and-cmdk` |
| Settings | Rail Settings (`/settings`) | `parity-i18n-and-settings` |
| Usage | Status bar and overflow (`/usage`) | `usage` |
| Auto-queue above 90% | New request composer and Mission Control | `mission-control` |
| Peek without switching project | Mission Control Open on a run | `mission-control` |
| CLI `cs` | Same use cases as the HTTP API | Rust workspace tests, `cs --help` |

Gaps closed in Shell v3 F1: editor tabs are gone; card navigation is a stacked slide-over; chrome matches the approved Orca density.
