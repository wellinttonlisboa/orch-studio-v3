# Code Studio

Clean-slate orchestration studio for coding agent CLIs — **Rust 1.100.1**, **Electron**, and **React 19**. The workspace follows **DDD**, **hexagonal (ports & adapters)**, **SOLID**, and strict layering with **no legacy v2 shims**, catch-all HTTP proxies, or migration layers.

**Version:** `3.0.0`

## Architecture (quick)

| Layer | Crate / app | Responsibility |
| --- | --- | --- |
| Domain | `domain` | Bounded contexts / aggregates — **pure, no I/O** |
| Application | `application` | Use-case slices + inbound/outbound ports (domain types only) |
| Contracts | `contracts` | Transport DTOs + domain mapping (server, desktop, CLI edges only) |
| Infrastructure | `infrastructure` | Adapters: agent CLIs, file-backed projects, `Clock`, SQLite read model |
| Composition | `bootstrap` | `Runtime` wiring (composition root) |
| HTTP adapter | `code-server` | Explicit v3 REST routes + SSE streams |
| CLI adapter | `code-cli` (`cs`) | Health, projects, board, flow, agents, settings, `serve` (desktop sidecar) |
| Desktop | `apps/desktop` | Electron shell + hexagonal React UI (`domain/` → `application/` → `presentation/` + `infrastructure/`) |

Dependency rule: **outer layers depend inward**; `domain` depends on nothing outside std + `thiserror` / `bitflags`.

See [ARCHITECTURE.md](./ARCHITECTURE.md), [AGENTS.md](./AGENTS.md), and [docs/README.md](./docs/README.md) for standing design rules, API contracts, and the documentation set.

## IDE shell

The desktop frame is the approved editor shell: Workspaces & Cards, editor tabs, Chat IDE, Git, board, and the Stage pipeline. Light is the default; dark follows the approved mockup. Feature parity is listed in [docs/ide-parity-matrix.md](./docs/ide-parity-matrix.md).

### Screenshots

| Surface | Light | Dark |
| --- | --- | --- |
| Chat IDE | ![Chat IDE in light theme](./docs/screenshots/ide-chat-light.png) | ![Chat IDE in dark theme](./docs/screenshots/ide-chat-dark.png) |
| Board | ![Board in light theme](./docs/screenshots/ide-board-light.png) | ![Board in dark theme](./docs/screenshots/ide-board-dark.png) |
| Git panel | ![Git panel in light theme](./docs/screenshots/ide-git-light.png) | ![Git panel in dark theme](./docs/screenshots/ide-git-dark.png) |
| Terminal split | ![Terminal split in light theme](./docs/screenshots/ide-terminal-light.png) | ![Terminal split in dark theme](./docs/screenshots/ide-terminal-dark.png) |
| Mission Control | ![Mission Control tab in light theme](./docs/screenshots/ide-mission-control-light.png) | ![Mission Control tab in dark theme](./docs/screenshots/ide-mission-control-dark.png) |
| Empty Chat IDE | ![Empty Chat IDE in light theme](./docs/screenshots/ide-empty-chat-light.png) | ![Empty Chat IDE in dark theme](./docs/screenshots/ide-empty-chat-dark.png) |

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
cargo build -p code-cli
./target/debug/cs --version    # 3.0.0
./target/debug/cs health
./target/debug/cs serve --bind 127.0.0.1:9470 --allow-origin http://127.0.0.1:5173

# Desktop UI (browser HTTP mode against a running sidecar)
cd apps/desktop
pnpm install
pnpm run dev
```

In browser mode, start the API with `--allow-origin http://127.0.0.1:5173`. It prints one JSON line with `api_base_url` and `api_token`; pass the token to Vite, which proxies `/api` and adds it to every call:

```bash
CODE_STUDIO_API_TOKEN=<api_token> pnpm run dev
```

Set `CODE_STUDIO_API_BASE_URL` as well when the API is not on `http://127.0.0.1:9470`.

## macOS local desktop build & install

From the repository root:

```bash
cargo build --release -p code-cli
cd apps/desktop
pnpm install --frozen-lockfile
mkdir -p sidecar-staging
cp ../../target/release/cs sidecar-staging/cs-darwin
chmod +x sidecar-staging/cs-darwin
pnpm run build:renderer:electron
pnpm run build:electron
pnpm exec electron-builder --config electron-builder.yml --mac
```

Install the generated `.app` from `apps/desktop/release/` (exact artifact name includes version and arch).

## Electron development

```bash
cargo build -p code-cli          # sidecar binary for dev
cd apps/desktop
pnpm install
pnpm dev                         # Vite renderer (terminal 1)
pnpm dev:electron                # Electron main + preload (terminal 2)
```

The main process creates a session token, hands it to the sidecar over standard input, waits for `/api/health`, and injects the base URL into the preload bridge as `window.codeStudio.apiBaseUrl`. The token stays in the main process, which adds it to the API calls of the app's own page.

## CLI reference (common)

| Command | Purpose |
| --- | --- |
| `cs --version` | Workspace semver |
| `cs health` | System health |
| `cs serve --bind HOST:PORT` | HTTP API; every call needs the session token or a paired device token (`--token-stdin`, `--allow-origin ORIGIN`) |
| `cs doctor`, `cs analyze`, `cs init` | Workspace / project bootstrap |
| `cs projects …`, `cs board …`, `cs git …` | Project & board operations |
| `cs agents detect`, `cs agents sync-rules` | Agent detection & rules |
| `cs settings …`, `cs skills …`, `cs quality …` | Settings, skills, metrics |

Full route listings live in [ARCHITECTURE.md](./ARCHITECTURE.md).

## Development & E2E testing

```bash
cd apps/desktop
pnpm run check && pnpm run typecheck && pnpm test && pnpm run build:desktop

# Playwright (starts code-server with isolated temp config + Vite preview)
pnpm run test:e2e:install   # once per machine / CI image
pnpm run test:e2e
```

E2E uses `XDG_CONFIG_HOME` and `HOME` under `apps/desktop/e2e/.data` so the database, settings, and indexes do not touch your real profile.

## Quality gates

- Workspace lints: `pedantic` Clippy, `unsafe_code` forbidden in domain/application
- Frontend: Biome, `tsc --noEmit` (renderer + Electron main/preload), Vitest (includes locale key parity), Vite + Electron production build
- CI: `.github/workflows/ci.yml` — `rust`, `frontend`, and `e2e` on Linux
- Release: `.github/workflows/release.yml` on `v*` tags (macOS aarch64/x86_64, Linux, Windows + `cs` CLI checksums)

## License

MIT OR Apache-2.0