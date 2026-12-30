# HTTP activity reference

## `GET /api/events/activity`

Server-sent events. Requires the session token or a paired device token.

### Query

| Name | Meaning |
| --- | --- |
| `after` | Replay events whose id is greater than this value. |

### Headers

| Name | Meaning |
| --- | --- |
| `Last-Event-ID` | Resume cursor. The server uses the greater of this header and `after`. |

### Event

```
id: 12
event: activity
data: {"event_id":12,"kind":"run_started","at_unix_ms":1710000000000,"working_agents":[...]}
```

`working_agents` is the same list as `GET /api/working-agents`.

### Heartbeat

```
:keepalive
```

## `GET /api/working-agents`

Snapshot of the agents that work now. Used for the first load and for the quit guard.
