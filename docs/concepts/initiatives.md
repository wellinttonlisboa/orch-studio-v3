# Initiatives

An initiative is cross-project work. A workspace names the repositories that belong together. The planning agent drafts a shared contract. A person approves it. Then each repository gets a child card, in waves, producer first.

## Workspace

Create a workspace before the first initiative:

```bash
cs workspace create --name Sansys --project sansys-shared --project sansys-pay --project sansys-agency
```

Membership is stored in the configuration folder. `cs workspace update` changes the name or the members.

## Lifecycle

1. New request → Initiative drafts the contract.
2. Needs you shows the contract. Approve starts wave 1. Request changes redrafts.
3. Consumers mount the producer worktree read-only.
4. Finished children open Draft PRs in merge order.
5. Stop all keeps worktrees and Draft PRs. Cancel rolls back after confirmation.

## Surfaces

- Mission Control groups the child runs under the initiative.
- `/initiatives/INIT-n` shows the contract, the waves, and the linked changeset.
- `cs initiative create|list|show|approve-contract|request-changes|stop|cancel`
- `GET/POST /api/initiatives` and `POST /api/initiatives/{id}/approve-contract|request-changes|stop|cancel|review-changeset`
