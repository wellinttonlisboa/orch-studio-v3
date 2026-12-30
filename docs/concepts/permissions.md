# Permissions

A run has a permission ceiling: `read_only`, `workspace_write`, or `approval_required`.

Additional roots sit beside that ceiling. A root is read-only unless the project sets `read_only=false`.

## Claude Code

| Ceiling | What the CLI receives |
| --- | --- |
| `read_only` | `--permission-mode default`, and `Edit`, `Write`, `NotebookEdit`, `Bash` refused |
| `workspace_write` | `--permission-mode acceptEdits` and `--settings` with the sandbox on |
| `approval_required` | `--permission-mode default` |

Each additional root is passed as `--add-dir <path>`. Each read-only root also adds `Edit(//<path>/**)` to `--disallowedTools` and to `--settings` `permissions.deny`.

## Grok Build

Grok Build (`cursor-agent`) receives `--add-dir <path>` for each root. It has no per-directory write deny. The prompt names every read-only root. A run that mounts a read-only root also receives `--sandbox enabled`.
