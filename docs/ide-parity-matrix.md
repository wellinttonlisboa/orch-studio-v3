# IDE parity matrix

Every feature of the pre-IDE app, where it lives in the IDE shell, and the spec that covers it.

| Feature | Where it lives now | Spec |
| --- | --- | --- |
| Overview | Editor tab from the Workspace rail (`/`) | `core-journeys`, `parity-overflow-and-cmdk` |
| Board | Editor tab `Board · <project>` (`/board`) | `kanban-v2-journey`, `parity-terminal-split` |
| Card journey | `/board/$cardId` and the Card journey tab | `core-journeys`, `refinement-qa-journey` |
| New request Card / Chat / Quick task | Title bar New request, `⌘N`, `⌥⌘1/2/3` | `mission-control`, `parity-chat-ide` |
| Needs you | Rail button (existing jump), overflow, `⌘K`, tab `/needs-you` | `needs-you-nav`, `ide-tabs-integration` |
| Mission Control | Rail tab `/mission-control` | `mission-control`, `ide-tabs-integration` |
| Registry | Overflow, `⌘K`, tab `/registry` | `registry`, `ide-tabs-integration` |
| Initiatives | Overflow, `⌘K`, tab `/initiatives` and `/initiatives/$id` | `initiatives`, `ide-tabs-integration` |
| Knowledge, local embeddings, PDF/Word | Rail Knowledge & Skills (`/knowledge`) | `parity-knowledge-ingestion` |
| Git | `/git` card panel and `/changes` project view | `parity-git-panel` |
| Doctor / Health | Overflow and `⌘K` (`/doctor`) | `needs-you-nav`, `parity-overflow-and-cmdk` |
| Stage hooks | Settings → Stage hooks | `parity-i18n-and-settings` |
| Devices | Settings → Devices & notifications | `parity-i18n-and-settings` |
| Vault | Overflow (`/vault`) | `parity-overflow-and-cmdk` |
| Sprints | Overflow (`/sprints`) | `parity-overflow-and-cmdk` |
| Quality | Overflow (`/quality`) | `parity-overflow-and-cmdk` |
| Journal | Overflow (`/journal`) | `terminal-journal` |
| Skills | Overflow (`/skills`) and Knowledge rail | `parity-overflow-and-cmdk` |
| MCP | Overflow (`/mcp`) | `parity-overflow-and-cmdk` |
| Agents | Overflow (`/agents`) | `parity-overflow-and-cmdk` |
| Settings | Rail Settings (`/settings`) | `parity-i18n-and-settings` |
| Usage | Overflow (`/usage`) | `usage` |
| Auto-queue above 90% | New request composer and Mission Control | `mission-control` |
| Peek without switching project | Mission Control Open on a run | `mission-control` |
| CLI `cs` | Same use cases as the HTTP API | Rust workspace tests, `cs --help` |

Gaps closed in Phase E: Needs you and Initiatives now have editor tabs; `/initiatives` lists initiatives instead of redirecting to Mission Control; empty states, dark tokens, shortcuts, and tab restore landed with this matrix.
