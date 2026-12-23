# Orch Studio v3 — Architecture

Phase 0 establishes a **clean-slate** workspace: one application core, multiple adapters, one React shell with two transports. There are **no** legacy compatibility routes, v2 config readers, or catch-all HTTP gateways.

## Workspace diagram

```mermaid
flowchart TB
  subgraph clients [Clients Phase 0]
    UI[apps/desktop React]
    CLI[orch-cli]
    HTTP[Browser / Vite dev]
  end

  subgraph adapters [Adapters]
    Tauri[orch-desktop Tauri IPC]
    Axum[orch-server axum HTTP+SSE]
  end

  subgraph app [Application]
    UC[orch-application use cases]
    Ports[Ports: ProjectRepository AgentRegistry]
    DTO[DTOs + specta types]
  end

  subgraph domain [Domain]
    DOM[orch-domain]
  end

  subgraph infra [Infrastructure]
    INF[orch-infrastructure]
  end

  UI -->|tauri_ipc| Tauri
  UI -->|http| Axum
  CLI --> UC
  HTTP --> Axum
  Tauri --> UC
  Axum --> UC
  UC --> Ports
  UC --> DTO
  UC --> DOM
  Ports -.-> INF
  INF --> DOM
```

## Crate dependency rules

```
orch-domain          (no orch crates, no async/http/tauri)
       ↑
orch-application     (only orch-domain + serde/specta for DTO typing)
       ↑
orch-infrastructure  (implements ports; tokio/which/filesystem)
       ↑
orch-server | orch-cli | orch-desktop
```

**Forbidden**

- `orch-domain` → I/O crates, `tokio`, `axum`, `tauri`, SQL, HTTP clients
- `orch-application` → infrastructure or framework crates
- Hidden “compat” modules or alternate API versions

## Use cases (Phase 0)

| Use case | Port(s) | Output DTO |
| --- | --- | --- |
| `GetSystemHealth` | none | `SystemHealthDto` |
| `DetectInstalledAgents` | `AgentRegistry` | `Vec<DetectedAgentDto>` |
| `ListProjects` | `ProjectRepository` | `Vec<ProjectDto>` |

## Agent adapters

Infrastructure registers seven providers: **Claude Code**, **Codex CLI**, **Cursor CLI**, **OpenCode**, **Gemini CLI**, **Kiro**, and **Generic Fallback**. Each declares `AgentCapabilities` (hooks, token stream, terminal, rule sync, MCP, headless). Optional capability traits (`SupportsHooks`, etc.) live on adapters only so CLI-specific strengths never leak into core ports.

Detection uses PATH resolution (`which`) and a `--version` / `version` probe.

## Frontend hexagon

```
src/application/ports.ts     StudioTransport (port)
src/adapters/tauriTransport.ts
src/adapters/httpTransport.ts
src/adapters/selectTransport.ts   picks IPC vs HTTP at runtime
```

User-visible strings use **i18next** (`en`, `pt-BR`, `es`) with dotted keys; Vitest asserts key parity across locale files.

## Configuration (v3 only)

Projects are stored in `~/.config/orch-studio/projects.json` (scaffold). Invalid stored rows are skipped with a log line — there is no import path from older Orch versions.

## Toolchain

- Rust **1.100.1**, edition **2024**
- Tauri **2.x** + **tauri-specta** `2.0.0-rc.30`
- React **19**, Vite **7**, Tailwind **4**, TanStack Router / Query **v5**, Zustand **5**, Biome, Vitest