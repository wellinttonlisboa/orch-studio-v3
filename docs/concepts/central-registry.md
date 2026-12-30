# Central registry

A registry is a git repository of shared skills, rules, hooks, workflows, and profiles. Code Studio clones it into a local cache, pins a commit in the project lockfile, and resolves one effective item per slug.

## Layers

| Layer | UI label | Lockfile id |
| --- | --- | --- |
| Organization | Organization | `org` |
| User | User | `user` |
| Workspace | Workspace | `workspace` |
| Project override | Project | (local files, not a git layer) |

Precedence is Project > Workspace > User > Organization.

## Repository layout

```
registry.toml
skills/<slug>/SKILL.md
rules/<slug>.md
hooks/<slug>/HOOK.md
workflows/<slug>.md
profiles/<slug>.md
```

`registry.toml`:

```toml
name = "Organization registry"
version = "1.0.0"
```

Item frontmatter:

```markdown
---
slug: architecture-ddd
version: 1.0.0
description: Keep domain logic independent of infrastructure
command: ./scripts/verify.sh --strict
---
```

`command` marks an executable. It does not run until its content hash is trusted.

## Project files

- `.code/registry.lock` — `url`, `ref`, and `commit` per registry
- `.code/registry/pins.toml` — items held at their current version
- `.code/registry/overrides/<kind>/<slug>.md` — local overrides

## Sync

Sync fetches each registry, lists incoming commits, groups item changes as added, changed, or removed, and previews the lockfile. New or changed executables require Approve & trust or Keep pinned. Apply writes the lock, checks out the commits, and materializes the effective set.

## Materialize

Managed output:

- `.claude/skills/` and `.claude/settings.json` hooks
- `.cursor/rules/*.mdc`
- a section of `AGENTS.md` between `<!-- BEGIN CODE STUDIO REGISTRY -->` and `<!-- END CODE STUDIO REGISTRY -->`

Writes are idempotent. Text outside the markers stays.

## CLI

```
cs registry add --url <git> --ref <tag-or-branch> --layer organization|user|workspace [--project <id>]
cs registry list
cs registry sync --project <id> [--apply] [--approve] [--keep-pinned]
cs registry pin --project <id> --kind skill <slug>
cs registry override --project <id> --kind skill <slug>
cs registry trust --project <id> <sha256>
cs registry materialize --project <id>
```

## HTTP

- `GET/POST /api/registry`
- `DELETE /api/registry/{id}`
- `GET /api/projects/{id}/registry`
- `POST /api/projects/{id}/registry/sync/preview`
- `POST /api/projects/{id}/registry/sync/apply`
- `POST /api/projects/{id}/registry/pin`
- `POST /api/projects/{id}/registry/override`
- `POST /api/projects/{id}/registry/trust`
- `POST /api/projects/{id}/registry/materialize`
