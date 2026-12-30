# Dispatch work

Card, Chat, and Quick task all start through the same run executor. That executor loads the project's additional roots before the CLI starts.

## Card

Start a card from the board or from Mission Control. The run works in the card worktree, with the project's additional roots mounted.

## Chat

Start a conversation. The run works in the project folder or in the isolated copy, with the same additional roots.

## Quick task

Start a quick task from Mission Control. The run uses the chosen project, agent, and permission, and still mounts that project's additional roots.

## Queue

When the chosen agent's plan is above 90%, the request waits. When it starts, it goes through the same executor, so the roots are mounted then as well.

## Follow the run

Mission Control, Overview *Running now*, and the Inbox badge follow `GET /api/events/activity`. See [Activity event bus](../concepts/activity-event-bus.md).
