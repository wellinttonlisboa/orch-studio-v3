# ADR 0002 — Central registry

## Status

Accepted

## Context

Teams share skills, rules, hooks, workflows, and profiles across projects. Copying those files by hand drifts. A project also needs a local override and a pin that survives the next sync.

Phase 1 adds a central registry: git repositories layered Organization, User, and Workspace, plus Project overrides on disk.

## Decision

### Layers and lockfile

A machine may configure one git registry per layer. The UI always says **Organization**. The lockfile stores that layer as `org`.

`.code/registry.lock` pins `url`, `ref`, and `commit` for each registry of the open project. Sync fetches remotes into a bounded local cache, shows incoming commits and a diff grouped by kind, previews the lockfile, then writes the lock only after approval.

### Manifest

A registry repository contains `registry.toml` (`name`, `version`) and folders `skills/`, `rules/`, `hooks/`, `workflows/`, and `profiles/`. Each item is a Markdown file with frontmatter `slug`, `version`, `description`, and optional `command` for executables.

### Resolution

Items resolve by slug. Precedence is Project > Workspace > User > Organization. A pin keeps the current version during sync. A project override lives under `.code/registry/overrides/`.

### Trust

Hooks and scripts from a registry never run until a person approves them. Trust is stored in TrustedCommands keyed by `registry-exec:` plus the SHA-256 of the command text. Sync lists new or changed executables and offers Approve & trust or Keep pinned.

### Materialize

The effective set is written into `.claude/`, `.cursor/rules/*.mdc`, and a marked section of `AGENTS.md`. Markers keep the write idempotent and leave user-authored content outside the markers untouched.

## Consequences

- The Registry page and `cs registry` share the same use cases.
- A project can see which layer won, pin an item, or override it locally.
- Untrusted executables stay inert after materialize.

## Alternatives rejected

- One global registry without layers: cannot express organization defaults versus a workspace override.
- Running new hooks on first sync: a registry commit would execute code before a person reviewed it.
- Rewriting whole agent files: would clobber local skills and rules.
