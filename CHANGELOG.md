# Changelog

All notable changes to Orch Studio v3 are documented here in English.

## [3.0.0-alpha.0] — Wave 7

### Added

- **Settings & developer profile:** machine-wide `settings.json`, theme (`system` / `dark` / `light`), language (`en`, `pt-BR`, `es`), developer profile fields, and global default agent CLI plus per-stage overrides (`plan`, `implement`, `review`).
- **Project agent defaults:** per-project overrides in `.orch-v3/settings.json` with `GetProjectAgentDefaults` / `UpdateProjectAgentDefaults` use cases.
- **Skills catalog:** kebab-case `SkillSlug`, markdown skills at `.orch-v3/skills/<slug>/SKILL.md` with YAML frontmatter, list/get/save/delete use cases, and a desktop Skills page (browse, search, edit, delete).
- **Quality & cost metrics:** session economics in `.orch-v3/quality/metrics.jsonl`, project/card summaries, gate verdict on each row, Quality page, and a compact card-level cost/quality section on the board.
- **Transports:** REST `/api/settings`, `/api/projects/{id}/settings/agents`, skills and quality routes; Tauri IPC commands; CLI `orch settings`, `orch skills`, and `orch quality`.

### Fixed

- Board flow invalidation now refetches all `["flow", …]` queries after approvals, questions, and worktree mutations (sidebar **Needs you** counts update without refocus).
- Pre-merge hardening: monotonic session metric ids, lossless skill frontmatter encoding, safe skills directory listing, resilient metrics JSONL reads, symlink guard on global settings, `404` for missing skills/projects, desktop settings hydration on startup, and surfaced settings/skills save errors.

## [3.0.0-alpha.0] — Wave 6

### Added

- Flow orchestration: `FlowGate` / guardrail evaluation, approvals, agent questions, and `.orch-v3/flow/` persistence with gate checks integrated into card moves to **Done**.
- Per-card git worktrees under `.orch-v3/worktrees/<card_id>` with list/create/remove use cases and CLI `orch flow check`.
- Tier 3 native CLI hooks (capability-gated) for Claude Code, Gemini CLI, and Kiro, invoking `orch flow check` as reinforcement.
- HTTP, Tauri IPC, CLI, and desktop UI for gates, approvals, questions, worktrees, and hook install/remove; **Needs you** now surfaces pending approvals and blocking questions.

## [3.0.0-alpha.0] — Wave 5

### Added

- Tier 2 structured telemetry parsers for Claude Code, Codex CLI, Cursor CLI, OpenCode, Gemini CLI, Kiro, plus a generic plain-line fallback, with recorded JSONL fixture tests.
- Capability-gated agent rule synchronizers writing Orch-managed steering files from `AGENTS.md` (and `.orch-v3/knowledge/rules/` when present).
- `SyncAgentRules` and `ParseAgentTelemetry` application use cases, HTTP `POST /api/projects/{id}/agents/sync-rules`, Tauri `sync_agent_rules`, and `orch agents sync-rules`.
- Desktop command palette (⌘K / Ctrl+K), collapsible sidebar motion, **Needs you** attention section, Agents panel **Sync rules** action, provider accent styling, and Light/Dark/System theme preference.
- Multi-OS `release.yml` matrix publishing Tauri bundles, `orch` CLI binaries, and SHA-256 checksums.

### Fixed

- Capability probe fallbacks now retain `probed_at` when a binary was located but `--help` probing failed.

## [3.0.0-alpha.0] — Waves 1–4 (milestones)

### Wave 4

- MCP server registry, probes, and RAG exposure policies per project.

### Wave 3

- Knowledge (ADRs, rules, memories), RAG indexing/search, and sprint reporting.

### Wave 2

- Doctor checks, project analyze/init flows, git and board APIs, and terminal streaming.

### Wave 1 / Slice 1 MVP

- Clean-slate v3 workspace: hexagonal Rust backend, Tauri + React desktop shell, project registration, agent detection, and health endpoints.