# Changelog

All notable changes to Orch Studio v3 are documented here in English.

## [3.0.0] — Waves 1–9 (stable)

Orch Studio **3.0.0** completes the v3 clean-slate program: hexagonal Rust backend, Tauri v2 + React 19 desktop, CLI and HTTP adapters, and vertical-slice frontends with full `en` / `pt-BR` / `es` i18n parity.

### Wave 9 — Final release

- **Desktop auto-updater:** `tauri-plugin-updater` + Settings **Updates** section (version, status, check, download progress, install & restart) with graceful browser/dev behavior.
- **Playwright E2E:** `apps/desktop/e2e/` exercises real `orch-server` + Vite preview journeys (workspace, board persistence, command palette FTS search, settings/devices/updates, skills, quality, language switching); CI `e2e` job on Linux.
- **Release polish:** version **3.0.0** across workspace and desktop manifests; `release.yml` generates signed updater artifacts when `TAURI_SIGNING_PRIVATE_KEY` is set; README and this changelog updated.

### Wave 8 — Devices, notifications & workspace index

- Device pairing, bearer auth, push subscription storage, attention feed, and SQLite FTS5 workspace search (command palette integration).

### Wave 7 — Settings, skills & quality

- Global/project settings, skills catalog, session quality metrics, and related transports (REST, IPC, CLI).

### Wave 6 — Flow orchestration

- Gates, approvals, agent questions, per-card git worktrees, and Tier 3 native CLI hooks.

### Wave 5 — Agents & desktop UX

- Telemetry parsers, agent rule sync, command palette, multi-OS release matrix, and provider styling.

### Waves 1–4

- Doctor, analyze/init, knowledge/RAG, MCP registry, git/board/terminal, and Phase 0 health/agents/projects.

## [3.0.0-alpha.0] — Wave 7 (historical)

See git history for milestone-level alpha notes prior to the 3.0.0 stable release.