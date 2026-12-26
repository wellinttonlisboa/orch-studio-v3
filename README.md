# Orch Studio v3

Clean-slate orchestration studio for coding agent CLIs — **Rust 1.100.1**, **Electron**, and **React 19**. The workspace follows **DDD**, **hexagonal (ports & adapters)**, **SOLID**, and strict layering with **no legacy v2 shims**, catch-all HTTP proxies, or migration layers.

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
| CLI adapter | `orch-cli` (`orch`) | Health, projects, board, flow, agents, settings, `serve` (desktop sidecar) |
| Desktop | `apps/desktop` | Electron shell + hexagonal React UI (`domain/` → `application/` → `presentation/` + `infrastructure/`) |

Dependency rule: **outer layers depend inward**; `orch-domain` depends on nothing outside std + `thiserror` / `bitflags`.

See [ARCHITECTURE.md](./ARCHITECTURE.md) and [AGENTS.md](./AGENTS.md) for standing design rules and API contracts.

## Prerequisites

- **Rust 1.100.1** (`rust-toolchain.toml` pins toolchain + `clippy` / `rustfmt`)
- **pnpm** (frontend)
- **Node.js 22+** (Vite, Electron tooling)

## Quickstart

```bash
# Rust verification
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# CLI / sidecar
cargo build -p orch-cli
./target/debug/orch --version    # 3.0.0
./target/debug/orch health
./target/debug/orch serve --bind 127.0.0.1:9470 --allow-origin http://127.0.0.1:5173

# Desktop UI (browser HTTP mode against a running sidecar)
cd apps/desktop
pnpm install
pnpm run dev
```

In browser mode, start the API with `--allow-origin http://127.0.0.1:5173`. It prints one JSON line with `api_base_url` and `api_token`; pass the token to Vite, which proxies `/api` and adds it to every call:

```bash
ORCH_API_TOKEN=<api_token> pnpm run dev
```

Set `ORCH_API_BASE_URL` as well when the API is not on `http://127.0.0.1:9470`.

## macOS local desktop build & install

From the repository root:

```bash
cargo build --release -p orch-cli
cd apps/desktop
pnpm install --frozen-lockfile
mkdir -p sidecar-staging
cp ../../target/release/orch sidecar-staging/orch-darwin
chmod +x sidecar-staging/orch-darwin
pnpm run build:renderer:electron
pnpm run build:electron
pnpm exec electron-builder --config electron-builder.yml --mac
```

Install the generated `.app` from `apps/desktop/release/` (exact artifact name includes version and arch).

## Electron development

```bash
cargo build -p orch-cli          # sidecar binary for dev
cd apps/desktop
pnpm install
pnpm dev                         # Vite renderer (terminal 1)
pnpm dev:electron                # Electron main + preload (terminal 2)
```

The main process creates a session token, hands it to the sidecar over standard input, waits for `/api/health`, and injects the base URL into the preload bridge as `window.orchDesktop.apiBaseUrl`. The token stays in the main process, which adds it to the API calls of the app's own page.

## CLI reference (common)

| Command | Purpose |
| --- | --- |
| `orch --version` | Workspace semver |
| `orch health` | System health |
| `orch serve --bind HOST:PORT` | HTTP API; every call needs the session token or a paired device token (`--token-stdin`, `--allow-origin ORIGIN`) |
| `orch doctor`, `orch analyze`, `orch init` | Workspace / project bootstrap |
| `orch projects …`, `orch board …`, `orch git …` | Project & board operations |
| `orch agents detect`, `orch agents sync-rules` | Agent detection & rules |
| `orch settings …`, `orch skills …`, `orch quality …` | Settings, skills, metrics |

Full route listings live in [ARCHITECTURE.md](./ARCHITECTURE.md).

## Development & E2E testing

```bash
cd apps/desktop
pnpm run check && pnpm run typecheck && pnpm test && pnpm run build:desktop

# Playwright (starts orch-server with isolated temp config + Vite preview)
pnpm run test:e2e:install   # once per machine / CI image
pnpm run test:e2e
```

E2E uses `XDG_CONFIG_HOME` and `HOME` under `apps/desktop/e2e/.data` so `projects.json` and `.orch-v3` indexes do not touch your real profile.

## Quality gates

- Workspace lints: `pedantic` Clippy, `unsafe_code` forbidden in domain/application
- Frontend: Biome, `tsc --noEmit` (renderer + Electron main/preload), Vitest (includes locale key parity), Vite + Electron production build
- CI: `.github/workflows/ci.yml` — `rust`, `frontend`, and `e2e` on Linux
- Release: `.github/workflows/release.yml` on `v*` tags (macOS aarch64/x86_64, Linux, Windows + `orch` CLI checksums)

## License

MIT OR Apache-2.0