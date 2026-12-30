# Local API

The sidecar listens on this machine. Every call except health needs the session token or a paired device token.

## Activity

- Snapshot: `GET /api/working-agents`
- Stream: `GET /api/events/activity`
- Resume: `Last-Event-ID` or `?after=<id>`

See [HTTP activity reference](../reference/http-activity.md).

## Storage

Recent activity events live in `code-studio.db`. The table is append-only and keeps the newest 512 events. The cache can be rebuilt from live state; the log is what resume reads.
