# Orch Studio v3 — Architecture

Clean-slate **DDD + Hexagonal (Ports & Adapters)** workspace. See [AGENTS.md](./AGENTS.md) for standing rules.

## Layer diagram

```mermaid
flowchart TB
  subgraph edge [Driving adapters]
    UI[presentation/ React]
    CLI[orch-cli]
    HTTP[orch-server]
    ELECTRON[Electron shell + orch sidecar HTTP]
  end

  subgraph contracts [orch-contracts]
    DTO[serde / specta DTOs]
  end

  subgraph app [orch-application]
    UC[Use case handlers per slice]
    Out[Outbound ports]
  end

  subgraph domain [orch-domain]
    BC[project / board / agent contexts]
  end

  subgraph infra [orch-infrastructure]
    Adapters[Per-adapter files]
  end

  subgraph root [orch-bootstrap]
    DI[Composition root]
  end

  UI --> app
  CLI --> UC
  HTTP --> UC
  ELECTRON --> UC
  edge --> DTO
  DTO --> UC
  UC --> Out
  UC --> domain
  Out --> Adapters
  Adapters --> domain
  DI --> Adapters
  DI --> Out
```

## Crate layout (vertical slices)

```
orch-domain/
  project/   project_id.rs, project_path.rs, display_name.rs, project.rs, error.rs
  board/     board.rs, card.rs, card_id.rs, card_status.rs, error.rs
  agent/     agent_kind.rs, capabilities.rs, detected_agent.rs, error.rs

orch-application/
  shared/ports/clock.rs, port_error.rs
  project/ports/project_repository.rs
  project/use_cases/list_projects/{query,handler,output}.rs
  agent/ports/{agent_provider,agent_registry}.rs
  agent/use_cases/detect_installed_agents/{...}.rs
  system/use_cases/get_system_health/{...}.rs

orch-infrastructure/
  agent/adapters/{claude_code,codex_cli,...}.rs
  agent/registry.rs
  project/persistence/{file_project_repository,projects_file_schema}.rs
  system/system_clock.rs

orch-contracts/
  system/system_health_dto.rs
  agent/detected_agent_dto.rs
  project/project_dto.rs

orch-bootstrap/   OrchRuntime + build_runtime()
orch-server/routes/{health,agents,projects}.rs
orch-cli/commands/{health,doctor_cli,analyze_cli,init_cli,agents_detect}.rs
apps/desktop/electron/ — main process spawns `orch serve`, preload exposes native bridges
```

## v3 API contracts (only these)

| Transport | Endpoints / commands |
| --- | --- |
| HTTP | Phase 0 health/agents/projects/SSE + Phase 1 project CRUD, git, board, terminal session/stream + Wave 2 `GET /api/v3/doctor`, `GET /api/v3/projects/{id}/doctor`, `POST /api/v3/projects/analyze`, `POST /api/v3/projects/init` |
| Desktop HTTP | Same v3 HTTP routes as `orch-server` against the loopback sidecar started by Electron; native folder picker / open-external via preload |
| CLI | `orch health`, `orch doctor` (`--project`, `--json`), `orch analyze <path>` (`--json`), `orch init <path>` (`--name`, `--git`, `--json`), `orch agents detect`, `orch projects …`, `orch board …`, `orch git …`, `orch serve` |

## API access

Every request passes `AuthorizeApiRequestHandler` before it reaches a route, on loopback too:

| Check | Rule | Refusal |
| --- | --- | --- |
| Host | On a loopback bind, `Host` must name this machine (blocks DNS rebinding) | `403 api_access.untrusted_host` |
| Origin | Browser pages must be in `--allow-origin`; a cross-origin request without `Origin` is refused | `403 api_access.untrusted_origin` |
| Credential | Session token or a paired device token; only `GET /api/health` and `POST /api/devices/pair/complete` go without | `401 api_access.missing_credential` / `api_access.invalid_credential` |

`orch-domain::api_access` holds the rules, `orch-application::api_access` the use case, and `orch-server/src/api_access.rs` only translates HTTP. Refusals carry a code and no text; the UI looks up `errors.<code>` in its catalogs.

The session token lives for one run. Electron creates it and pipes it to `orch serve --token-stdin`, so it never appears in the process list or in the environment that agent CLIs and terminals inherit.

## Board writes

`BoardRepository` has no `save`: a change starts with `edit()`, which holds an operating system lock on that board, and ends with `BoardEdit::save()`. Dropping the edit changes nothing. The lock covers the app, the CLI, and agent outcomes alike; its file lives in `locks/` under the configuration folder, not in the project. The file is replaced in one step, so reading never waits and never sees half a board.

Do not begin a second edit while holding one, and keep long work outside it. Starting an agent happens inside the edit on purpose: a run that does not start leaves the card as it was, and two requests cannot start two agents.

A board held for more than 30 seconds answers `409 board.busy`. A stored card that cannot be read answers `409 board.unreadable_card`, because saving would drop it.

## Agent executions

`ResolveStageExecutionHandler` turns the project's agent profiles into the `AgentExecutionSettings` of a run: the profile bound to the stage gives the ceiling and the instructions; model and effort apply only when the running provider is the profile's own and its catalog still offers them. A stage without a profile runs read-only. Free sessions have no profile and run as `approval_required`, with the earlier messages in each prompt (`session_turn_prompt`).

Each provider has one file in `orch-infrastructure/src/agent/headless/` that writes its command line. Nobody can answer a prompt during these runs, so what the ceiling does not grant is refused:

| Provider | `read_only` | `workspace_write` | `approval_required` |
| --- | --- | --- | --- |
| Claude Code | `dontAsk` without edit tools or Bash | `acceptEdits`, commands only inside its sandbox | `dontAsk` (the user's own allow rules still hold) |
| Codex | sandbox `read-only` | sandbox `workspace-write` | sandbox `read-only` |
| Cursor | mode `ask` | `--force` with the sandbox on | print mode, approvals rejected |
| Gemini CLI | `plan` | `auto_edit` | `default` |
| Kiro | trusts `read,grep` | trusts `read,grep,write` | trusts `read,grep` |
| OpenCode | agent `plan` | agent `build` | agent `plan` |

### MCP servers in a run

`ConnectMcpServersHandler` picks the servers: the ones chosen in the profile, or every enabled server when none is chosen; a project server replaces the global one of the same id. `vault:global/KEY` and `vault:project:<id>/KEY` inside headers and environment entries are resolved for the profile that runs. A chosen server whose secret is missing stops the run (`409 mcp.secret_unavailable`); an unchosen one is left out. Free sessions have no profile, so servers that need a secret do not reach them.

Choosing a server also allows its tools, whatever the ceiling: the ceiling limits the workspace, not outside services.

| Provider | How the servers arrive |
| --- | --- |
| Claude Code | `--mcp-config` file and `--allowedTools mcp__<id>` |
| Codex | `-c mcp_servers.<id>…`, with values in the environment |
| Cursor | plugin folder through `--plugin-dir`, with `--approve-mcps` |
| Gemini CLI | settings file through `GEMINI_CLI_SYSTEM_SETTINGS_PATH`; the folder must be trusted in Gemini |
| Kiro | temporary agent file in its `agents` folder |
| OpenCode 1 | `OPENCODE_CONFIG_CONTENT` |

Files live in `runs/` under the configuration folder, readable by the current user only, and are removed when the process ends. Credentials never go in the arguments.

The generic provider receives only the prompt, without MCP servers: its ceiling cannot be enforced.

## Agent extensibility (OCP)

Each CLI adapter file declares its own [`AgentKind`](crates/orch-domain/src/agent/agent_kind.rs) metadata (`slug`, `label`, `ordinal`). Detection results sort by `ordinal` — **no** central `match` on string kinds in application code.

## Frontend

```
domain/ → application/ports + useCases → presentation/
infrastructure/transport/http/ → maps contract DTOs → domain; `infrastructure/desktop/` reads preload bridge
app/composition.ts selects transport + provides gateways
```

### Presentation UI catalog & motion

| Concern | Rule |
| --- | --- |
| Reusable primitives | `presentation/components/ui/*.tsx` — official [shadcn/ui](https://ui.shadcn.com/docs/components) via `apps/desktop/components.json` (including `Empty`, `Card`, `Tabs`, `Button`, …) |
| Derived Orch components | Exactly five in the catalog: `StatusPill`, `PanelHeader`, `BoardColumn`, and `BoardCard` from shadcn primitives; `AnimatedIcon` wraps `@animateicons/react/lucide` (no shadcn icon primitive) |
| Feature screens | Import official primitives and the five derived components from `presentation/components/ui/` — no ad-hoc duplicated controls |
| `cn` helper | Single implementation: `presentation/lib/cn.ts` |
| Motion | `motion/react` + `PresentationMotionProvider` (`MotionConfig reducedMotion="user"`) |
| CSS animation utilities | `tw-animate-css` imported in `styles/global.css` |
| Animated icons | `@animateicons/react` (`useIconHover`) + `lucide-react`; wired via `button` and `animated-icon` |
| Forbidden | Manual CSS `@keyframes` for product UI animations |