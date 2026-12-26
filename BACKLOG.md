# Backlog

What was left for later, so that nothing is lost between refactors. An entry leaves this file in the change that solves it.

## Next steps already agreed

1. **Text out of the code.** About 900 `PortError` messages, 137 `println!` in the CLI, and 12 screens that show raw server messages still have fixed text. They become codes, translated in `en`, `pt-BR`, and `es`.
2. **Rename to Code Studio.** Command `cs`, project folder `.code`, crates without a prefix, new Electron `appId`.

## Live agent output, the way t3code does it

**Today:** a run or a conversation shows raw lines. Tokens and cost are read only for Claude Code and Cursor, at the end. Parsers for the stream of seven CLIs exist in `orch-infrastructure/src/agent/telemetry`, with tests, and nothing uses them.

**Goal:** the screen shows what the agent is doing, not what the CLI prints. [t3code](https://github.com/pingdotgg/t3code) (MIT) is the reference:

- One adapter per provider turns its native stream into the same typed items: message, reasoning, plan and to-do list, command, file change, MCP tool, web search, subagent, approval request, question, context compaction, error.
- Every item has a life: in progress, completed, failed, or declined. When a run ends, for any reason, its open items are settled.
- Screens read items and declared capabilities, never the name of a provider. What a provider cannot do is not offered.
- Usage tells input, cached, output, and reasoning tokens, and says whether the numbers are complete, partial, or unavailable instead of showing zero.
- Reaching a usage limit is its own state, with the time it resets, not a generic failure.
- Adapters are tested by replaying streams recorded from the real CLIs.

**Steps:**

1. Domain: `AgentOutputItem`, its states, and `AgentUsage`, replacing `AgentTelemetryEvent`.
2. Connect the existing parsers to card runs and conversations; keep the raw text as a fallback for unknown lines.
3. Record real streams of each CLI as fixtures and correct the parsers with them.
4. Store the items of a run in `orch.db`, so that a finished run can be read again.
5. Screen: grouped items with collapsed commands and diffs, running usage, and limits. Mockup first.
6. Answer approvals and questions while the agent works, for the CLIs that allow it. This needs a two-way process instead of one call per turn.

## Agents and runs

- Skills picked in an agent profile do not reach the CLI.
- Free conversations ignore the default CLI chosen in the settings.
- Guided review only knows `cargo test` and `cargo clippy`; other stacks need their own commands, taken from the project.
- Approving a gate changes the stage without firing stage hooks and automations; only the advance button does.
- The card page asks again forever when the server refuses its worktree plan.

## MCP

- Search in the public MCP registry, besides the 26 recommended servers.

## API and storage

- Routes that no screen uses: linking cards to sprints, global sprint details, push subscriptions, and single ADR, rule, and memory. Use or remove them.
- `shared/database/previous_storage.rs` imports what earlier builds stored. Remove it once every machine has opened the new version.

## Needs a person

- Opening the app with real data after the storage change: projects, MCP sign-ins, vault keys, and conversations.
- Each stage with each installed CLI, and MCP sign-ins with real services.
- The browser tests (`pnpm run test:e2e`), updated and not run since the API was closed.
