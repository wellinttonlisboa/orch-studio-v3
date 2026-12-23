# Orch Studio v3 (Phase 0)

Clean-slate orchestration studio for coding agent CLIs — **Rust 1.100.1**, **Tauri v2**, and **React 19**. The workspace follows **DDD**, **hexagonal (ports & adapters)**, **SOLID**, and strict layering with **no legacy v2 shims**, catch-all HTTP proxies, or migration layers.

**Version:** `3.0.0-alpha.0`

## Architecture (quick)

| Layer | Crate / app | Responsibility |
| --- | --- | --- |
| Domain | `orch-domain` | Bounded contexts / aggregates — **pure, no I/O** |
| Application | `orch-application` | Use-case slices + inbound/outbound ports (domain types only) |
| Contracts | `orch-contracts` | Transport DTOs + domain mapping (server, desktop, CLI edges only) |
| Infrastructure | `orch-infrastructure` | Adapters: agent CLIs, file-backed projects, `Clock` |
| Composition | `orch-bootstrap` | `OrchRuntime` wiring (composition root) |
| HTTP adapter | `orch-server` | Explicit v3 routes + SSE health stream |
| CLI adapter | `orch-cli` (`orch`) | Health, agent detect, `serve` |
| Desktop | `apps/desktop` | Hexagonal UI: domain → application → infrastructure (Tauri/HTTP) |

Dependency rule: **outer layers depend inward**; `orch-domain` depends on nothing outside std + `thiserror` / `bitflags`.

See [ARCHITECTURE.md](./ARCHITECTURE.md) and [AGENTS.md](./AGENTS.md) for standing design rules and contracts.

## v3 API & IPC contracts (only these)

| Transport | Contract |
| --- | --- |
| HTTP | `GET /api/health`, `GET /api/agents/detected`, `GET /api/projects`, `GET /api/events/health` (SSE) |
| Tauri IPC | `get_system_health`, `detect_installed_agents`, `list_projects` |
| CLI | `orch --version`, `orch health`, `orch agents detect`, `orch serve --bind 127.0.0.1:9470` |

DTOs live in **`orch-contracts`** (Rust) and map to/from domain at adapter boundaries. TypeScript IPC bindings are generated via **Tauri Specta v2** into `apps/desktop/src/infrastructure/generated/bindings.ts` (infrastructure layer only).

## Prerequisites

- **Rust 1.100.1** (`rust-toolchain.toml` pins toolchain + `clippy` / `rustfmt`)
- **pnpm** (frontend)
- Linux desktop dev: WebKit/GTK dev packages (see CI workflow)

## Local development

```bash
# Rust checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -- -D warnings
cargo test --workspace

# CLI
cargo run -p orch-cli -- health
cargo run -p orch-cli -- agents detect
cargo run -p orch-cli -- serve --bind 127.0.0.1:9470

# Frontend (HTTP mode — point at orch-server)
cd apps/desktop
pnpm install
pnpm run dev

# Regenerate IPC bindings after changing Tauri commands / DTOs
pnpm run bindings   # or: cargo run -p orch-desktop --bin export_bindings

# Tauri desktop
cd apps/desktop
pnpm tauri dev      # requires @tauri-apps/cli on PATH or via pnpm dlx
```

Set `VITE_ORCH_API_URL` when the HTTP API is not on `http://127.0.0.1:9470`.

## Quality gates

- Workspace lints: `pedantic` Clippy, `unwrap_used` denied in domain/application, `unsafe_code` forbidden in domain/application
- `deny.toml` for `cargo-deny` (CI can be extended to run it)
- Frontend: Biome, `tsc --noEmit`, Vitest (includes locale key parity test), Vite production build
- CI: `.github/workflows/ci.yml` (Linux). Release builds: `.github/workflows/release.yml` on `v*` tags.

## License

MIT OR Apache-2.0