# Local API

The sidecar listens on this machine. Every call except health needs the session token or a paired device token.

## Activity

- Snapshot: `GET /api/working-agents`
- Stream: `GET /api/events/activity`
- Resume: `Last-Event-ID` or `?after=<id>`

See [HTTP activity reference](../reference/http-activity.md).

## Initiatives

- Workspaces: `GET/POST /api/project-workspaces`, `GET/PUT /api/project-workspaces/{id}`
- Initiatives: `GET/POST /api/initiatives`, `GET /api/initiatives/{id}`
- Contract: `POST /api/initiatives/{id}/approve-contract` and `.../request-changes`
- Run: `POST /api/initiatives/{id}/stop`, `.../cancel`, `.../review-changeset`

See [Initiatives](../concepts/initiatives.md).

## Registry

- Catalog: `GET/POST /api/registry`, `DELETE /api/registry/{id}`
- Project overview: `GET /api/projects/{id}/registry`
- Sync: `POST /api/projects/{id}/registry/sync/preview` and `.../sync/apply`
- Pin, override, trust, materialize: `POST /api/projects/{id}/registry/pin|override|trust|materialize`

See [Central registry](../concepts/central-registry.md).

## Storage

Recent activity events live in `code-studio.db`. The table is append-only and keeps the newest 512 events. The cache can be rebuilt from live state; the log is what resume reads.
