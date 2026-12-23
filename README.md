# Orch Studio v3

Clean-slate orchestration studio for coding agent CLIs — **Rust 1.100.1**, **Tauri v2**, and **React 19**. The workspace follows **DDD**, **hexagonal (ports & adapters)**, **SOLID**, and strict layering with **no legacy v2 shims**, catch-all HTTP proxies, or migration layers.

**Version:** `3.0.0`

## Architecture (quick)

| Layer | Crate / app | Responsibility |
| --- | --- | --- |
| Domain | `orch-domain` | Bounded contexts / aggregates — **pure, no I/O** |
| Application | `orch-application` | Use-case slices + inbound/outbound ports (domain types only) |
| Contracts | `orch-contracts` | Transport DTOs + domain mapping (server, desktop, CLI edges only) |
| Infrastructure | `orch-infrastructure` | Adapters: agent CLIs, file-backed projects, `Clock`, SQLite read model |
| Composition | `orch-bootstrap` | `OrchRuntime` wiring (composition root) |
| HTTP adapter | `orch-server` | Explicit v3 REST routes + SSE streams |
| CLI adapter | `orch-cli` (`orch`) | Health, projects, board, flow, agents, settings, `serve` |
| Desktop | `apps/desktop` | Hexagonal UI: `domain/` → `application/` → `presentation/` + `infrastructure/` transports |

Dependency rule: **outer layers depend inward**; `orch-domain` depends on nothing outside std + `thiserror` / `bitflags`.

See [ARCHITECTURE.md](./ARCHITECTURE.md) and [AGENTS.md](./AGENTS.md) for standing design rules and API contracts.

## Prerequisites

- **Rust 1.100.1** (`rust-toolchain.toml` pins toolchain + `clippy` / `rustfmt`)
- **pnpm** (frontend)
- Linux desktop dev: WebKit/GTK dev packages (see CI workflow)

## Quickstart

```bash
# Rust verification
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# CLI
cargo build -p orch-cli
./target/debug/orch --version    # 3.0.0
./target/debug/orch health
./target/debug/orch serve --bind 127.0.0.1:9470

# Desktop UI (HTTP mode against orch-server)
cd apps/desktop
pnpm install
pnpm run dev
```

Set `VITE_ORCH_API_URL` when the HTTP API is not on `http://127.0.0.1:9470`.

## CLI reference (common)

| Command | Purpose |
| --- | --- |
| `orch --version` | Workspace semver |
| `orch health` | System health |
| `orch serve --bind HOST:PORT` | HTTP API (loopback skips device bearer auth) |
| `orch doctor`, `orch analyze`, `orch init` | Workspace / project bootstrap |
| `orch projects …`, `orch board …`, `orch git …` | Project & board operations |
| `orch agents detect`, `orch agents sync-rules` | Agent detection & rules |
| `orch settings …`, `orch skills …`, `orch quality …` | Settings, skills, metrics |

Full route and IPC listings live in [ARCHITECTURE.md](./ARCHITECTURE.md).

## Desktop build & auto-update

```bash
cd apps/desktop
pnpm install
pnpm run bindings    # after changing Tauri commands / DTOs
pnpm run build
pnpm tauri build     # release bundles under src-tauri/target/release/bundle/
```

Signed updates use `tauri-plugin-updater`:

- Set `TAURI_SIGNING_PRIVATE_KEY` (and optional password) when building release artifacts.
- Set `TAURI_UPDATER_PUBKEY` to the matching public key content for runtime verification.
- Release workflow enables `createUpdaterArtifacts` only when a signing key secret is present.

The in-app **Settings → Updates** section checks GitHub Releases (`latest.json`) when running the signed desktop app.

## Development & E2E testing

```bash
cd apps/desktop
pnpm run check && pnpm run typecheck && pnpm test && pnpm run build

# Playwright (starts orch-server with isolated temp config + Vite preview)
pnpm run test:e2e:install   # once per machine / CI image
pnpm run test:e2e
```

E2E uses `XDG_CONFIG_HOME` and `HOME` under `apps/desktop/e2e/.data` so `projects.json` and `.orch-v3` indexes do not touch your real profile.

## Quality gates

- Workspace lints: `pedantic` Clippy, `unsafe_code` forbidden in domain/application
- Frontend: Biome, `tsc --noEmit`, Vitest (includes locale key parity), Vite production build
- CI: `.github/workflows/ci.yml` — `rust`, `frontend`, and `e2e` on Linux
- Release: `.github/workflows/release.yml` on `v*` tags (macOS aarch64/x86_64, Linux, Windows + `orch` CLI checksums)

## License

MIT OR Apache-2.0