# CLI spawn reference

Every Card, Chat, and Quick task dispatch loads `[workspace.additional_roots]` before the CLI starts.

## Claude Code

```
claude -p --output-format stream-json --verbose --input-format stream-json --permission-prompt-tool stdio --add-dir <path> …
```

Workspace-write runs also receive `--permission-mode acceptEdits` and `--settings` with the sandbox on.

A read-only root adds `Edit(//<absolute-path>/**)` to `--disallowedTools` and to `permissions.deny` in `--settings`.

## Grok Build (`cursor-agent` / `agent`)

```
cursor-agent -p --output-format stream-json --add-dir <path> …
```

Workspace-write runs already pass `--force --sandbox enabled`. A run that mounts a read-only root keeps `--sandbox enabled`. The CLI has no per-directory write deny, so the prompt names each read-only root.

## Other CLIs

Codex, Gemini, OpenCode, Kiro, and a generic CLI receive the mounted-roots note in the prompt. They do not receive `--add-dir` until that CLI grows an equivalent flag.
