# ADR 0005 — Git panel per card worktree

## Status

Accepted

## Context

Phase A gave every card its own git worktree and branch. Git actions still ran on the project checkout through `/changes` and `cs git`. That would mix a person's main folder with card work.

Phase B of the IDE package adds Orca-like git actions on the card worktree: stage, commit, push, pull, and the pull request.

## Decision

### A separate card git context

Card git lives in `card_git`. Each action is one use case. The `CardGitRepository` port runs only in infrastructure, through the git CLI, and only inside the folder `project_root + spec.worktree_path()`. The adapter refuses the main checkout, a missing worktree, a branch that is not the card branch, paths that leave the worktree, and writes into a read-only additional root.

Branch switch is not offered. The card owns the branch.

Discard needs `confirm=true`. Force-push needs `force` and `confirm_force`, and uses `--force-with-lease`.

### Surfaces

HTTP: `/api/projects/{id}/cards/{card_id}/git/{status,diff,stage,unstage,discard,commit,amend,commit-and-push,push,pull,fetch,sync,message,pr}`.

CLI: `cs card git status|stage|unstage|discard|commit|push|pull|sync|pr`.

The activity bus publishes `card_git_status_changed`, `card_git_commit_created`, `card_git_pushed`, and `card_git_pr_opened`, so board `+N −N` chips and the status bar refresh.

`/git` opens the card Git panel and keeps `card` and `file` in the query. `/changes` stays the project-level git view.

Diffs render with `@pierre/diffs` and Shiki: unified and split, light and dark, virtualized when several files are open.

Until the IDE shell of Phase C, the panel mounts on `/git` as a self-contained workspace.

## Consequences

A card commit never writes the person's main checkout. Opening a pull request still uses the existing host integration. Force-push stays behind a destructive confirm.
