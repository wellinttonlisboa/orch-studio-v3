# Additional roots

A project may name secondary folders in `.code/project.toml`:

```toml
[workspace]
additional_roots = [
  { id = "docs", label = "Docs", path = "/absolute/docs", read_only = true, overlay_mode = "read_only_mount" },
]
```

Each root has a label, a path, `read_only`, and an overlay mode.

## Default

A mounted root is **read-only** unless the project sets `read_only=false`. A missing `read_only` field is treated as `true`. The HTTP add body also defaults `read_only` to `true`.

The app never writes into a secondary root by default.

## What each CLI receives

Every Card, Chat, and Quick task dispatch loads the project's additional roots before the CLI starts, including Mission Control requests and queued requests.

| CLI | Arguments | Read-only enforcement |
| --- | --- | --- |
| Claude Code | `--add-dir <path>` once per root | Deny `Edit(//<path>/**)` for each read-only root, in `--disallowedTools` and `--settings` `permissions.deny`. Workspace-write runs keep the sandbox (`allowUnsandboxedCommands: false`). |
| Grok Build / `cursor-agent` | `--add-dir <path>` once per root | The CLI has `--add-dir` and no per-directory write deny. Read-only roots are named in the prompt. A workspace-write run that mounts a read-only root also passes `--sandbox enabled`. |
| Other CLIs | No extra-dir flag is wired | The prompt names each root and whether it is read-only. |

`--add-dir` grants the same file access as the working directory. That is why Claude also receives deny rules: without them a workspace-write run could edit a secondary root.

## Prompt note

When a run has additional roots, the prompt begins with a note that lists each label, path, and whether it is read-only.
