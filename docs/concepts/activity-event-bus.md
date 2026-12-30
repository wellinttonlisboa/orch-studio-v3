# Activity event bus

Mission Control, Overview *Running now*, and the Inbox badge follow one stream: `GET /api/events/activity`.

## What is published

The bus is append-only. Each event has a monotonic `event_id` and one kind:

| Kind | When |
| --- | --- |
| `run_started` | A run began |
| `needs_you` | A run waits for a person |
| `run_finished` | A run ended |
| `queue_changed` | The request queue changed |
| `activity_changed` | The agents at work changed for another reason |

Each event also carries the agents that work now, so a client can refresh without a second poll.

## Resume

- SSE `id` is the event id.
- Reconnect with `Last-Event-ID`.
- Or open `GET /api/events/activity?after=<id>`.
- Recent events are kept in `code-studio.db` (bounded).
- Heartbeats are SSE comments (`:keepalive`).
- A slow reader that lags the broadcast is disconnected and resumes from the log.

## Frontend

The desktop gateway stores the last event id and reopens the stream with `?after=`. Mission Control, Overview, and the Inbox subscribe to that stream. The first load may still call `GET /api/working-agents`; the 2-second server poll is gone.
