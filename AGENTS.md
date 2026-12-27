# Code Studio — Agent Design Rules

Permanent standing rules for `code-studio`. **Zero legacy from v2.** No compatibility shims, catch-all HTTP proxies, or migration layers.

## Vertical slices (required)

- Organize by **Bounded Context → Aggregate / Use Case → single concept per file**.
- **Forbidden horizontal buckets** that mix unrelated concepts: `ids.rs`, `dto.rs`, `ports.rs`, `error.rs`, `use_cases.rs`, `handlers.rs`, `providers.rs`, `routes.rs`, `commands.rs`.
- **A use case is one file** with its query, handler, and output: `board/use_cases/approve_card_gate.rs`. Its tests go inline or in `approve_card_gate_test.rs` beside it.
- Prefer `project/project_id.rs` over a shared `ids.rs`.

## Clean Architecture dependency rule

| Crate | May depend on | Must not |
| --- | --- | --- |
| `domain` | std, `thiserror`, `bitflags` | I/O, async, `serde`, `specta`, `chrono`, HTTP/Tauri/SQL |
| `application` | `domain`, `thiserror`, `async-trait` | `serde`, `specta`, `chrono`, infrastructure, frameworks |
| `infrastructure` | `application`, `domain`, I/O crates | Composition root (use `bootstrap`) |
| `contracts` | `domain`, `application`, `serde`, `specta` | Domain logic; only transport DTOs + mappers |
| `bootstrap` | Wires adapters to ports, one file per context in `runtime/` | Business rules |
| Edge (`code-server`, `code-cli`, Electron shell) | `application`, `contracts`, `bootstrap` | Skip application layer |

- **Outbound ports** return **domain types** (`Project`, `DetectedAgent`, …).
- **DTO mapping** happens only at driving adapters (`code-server`, `code-cli`, `apps/desktop` renderer).
- Inject **time** via `Clock` port — never call `chrono` from `application`.

## Storage rule

- **Shared with the team** → files in the project's `.code/`, one file per item where possible.
- **Edited by a person on this machine** → JSON in the configuration folder, written with `atomic_write`.
- **Recorded by the app** → `code-studio.db`, through `shared/database`. Use `Records<T>` for documents that are only read whole, and a table in the context's `schema.sql` for what is searched or added up. A released schema never changes: add a version.
- **Derived** → a cache that can be deleted at any time.
- Adapters receive the configuration folder or the `Database`; they never look for the home folder themselves.

## Frontend hexagon (`apps/desktop/src`)

- `domain/` — pure TypeScript models (no Electron preload, no generated bindings).
- `application/` — ports, `gateways.ts` (what hooks get them from), and use-case hooks (domain types only). No text and no toasts: a mutation says `meta: { announceFailure: true }` for failures (or a catalog key for those without a message of their own), and the screen that called it announces success.
- `presentation/` — React UI.
- `infrastructure/` — `generated/bindings.ts`, HTTP/Electron adapters, mappers.
- `app/composition.ts` — gateway wiring and transport selection; only `app/` imports it.
- Biome `noRestrictedImports` blocks inner layers from importing outer ones, and `application/` from importing i18n or toasts.

## Frontend component catalog & motion (mandatory)

- **Official shadcn/ui:** Base primitives in `apps/desktop/src/presentation/components/ui/` **must** match the official [shadcn/ui](https://ui.shadcn.com/docs/components) registry (via `apps/desktop/components.json` and `shadcn` CLI or equivalent source), including `data-slot` attributes and standard variants/exports (`Empty`, `Card`, `Tabs`, …). Feature views import these primitives directly — never duplicate raw control markup in feature folders.
- **Derived Code Studio catalog (exactly five):** `StatusPill`, `PanelHeader`, `BoardColumn`, and `BoardCard` compose official shadcn/ui primitives (`Badge`, `Separator`, `Card`, …) inside `presentation/components/ui/` only; `AnimatedIcon` wraps `@animateicons/react/lucide` (shadcn/ui has no icon primitive).
- **Catalog location:** every reusable UI primitive lives under `apps/desktop/src/presentation/components/ui/` — **one component per file**, built with **shadcn/ui** (`class-variance-authority`, `cn` in `presentation/lib/cn.ts`, Tailwind CSS v4 `@theme` tokens + `tw-animate-css`, Radix primitives).
- **Feature views** (shell, board, git, terminal, projects, agents, …) must **consume catalog primitives only** — no duplicated styled buttons, cards, badges, inputs, selects, tabs, or modals in feature folders. Add new reusable UI to `presentation/components/ui/` first, then import it from features.
- **Animation & icons:** use **`tw-animate-css`** (enter/exit utilities), **`motion/react`** with `<MotionConfig reducedMotion="user">` on the presentation root, and **`@animateicons/react`** / **`lucide-react`** for interactive icon motion (`useIconHover` on controls). **Forbidden:** hand-written CSS `@keyframes` for UI motion.
- **No fixed text for users, backend included:** the API returns stable codes (`area.reason`) and the name they mention (`subject`), never sentences. Domain errors display as `code` or `code: subject`; `PortError::rejected` reads them, `PortError::invalid`, `missing`, and `unreadable` name a code directly, and everything else is a technical detail for the log.
- **Messages of the codes** live in `locales/errors/{en,pt-BR,es}.json`, shared by the desktop app (`errors.<code>`) and the command line; texts of the command line live in `locales/cli`, its `--help` in `locales/help`, and what the desktop shell says before there is a page in `locales/desktop`. What the backend tells about its own actions is an `ActivityText`: words of a person or of a program, or a code (`activity.*`) with values, never a sentence. Tests fail when a code has no message, a message has no code, or a language misses one. Screens show failures with `useErrorText` or `RequestErrorText`, never with `error.message`.
- **i18n:** all user-visible strings via `react-i18n` with parity across `en`, `pt-BR`, and `es`.

## Toolchain

- Rust **1.100.1**, edition **2024**
- Electron desktop shell, React **19**
- No deprecated crates or npm packages in the workspace

## Leftovers

- What a change leaves for later goes to `BACKLOG.md`; the change that solves an entry removes it.
- No switches for tests in production code, environment variables included: tests put stand-ins behind the ports (`TestDoubles`).

## Verification before PR

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/desktop && pnpm run check && pnpm run typecheck && pnpm test && pnpm run build:desktop
```