# Backlog

What was left for later, so that nothing is lost between refactors. An entry leaves this file in the change that solves it.

## Live agent output, the way t3code does it

**Today:** a run or a conversation shows raw lines. Tokens and cost are read only for Claude Code and Cursor, at the end. Parsers for the stream of seven CLIs exist in `infrastructure/src/agent/telemetry`, with tests, and nothing uses them.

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
4. Store the items of a run in `code-studio.db`, so that a finished run can be read again.
5. Screen: grouped items with collapsed commands and diffs, running usage, and limits. Mockup first.
6. Answer approvals and questions while the agent works, for the CLIs that allow it. This needs a two-way process instead of one call per turn.

## Text still written in the code

Failures are codes already. These are contents that the backend writes in English and a screen shows as they are; each becomes a code plus its values, like the failures:

- Checks of the doctor and of the project doctor.
- Findings of the guided review and of the spec analysis, such as "Missing required artifact".
- Names of the rollout criteria and of its validation items.
- Titles of attention items ("Gate blocked: …", "Needs you: …") and summaries of automations.
- Titles and failure details of journal entries, including why a run failed.
- Default titles of checkpoints and of the assisted exit, and the follow-up text of a hotfix.
- Names of the built-in agent roles.
- `request.missing_field` mentions the technical name of the field.
- Help of the command line (`--help`) and the messages of its argument parser, which come from clap in English.
- Texts of the desktop shell when the sidecar does not start.

Answers of the MCP server (`cs mcp serve`) stay in English on purpose: agents read them, not people.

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
- `shared/database/previous_storage.rs` imports what earlier builds stored, and `shared/previous_name` and the previous keychain service carry over the previous name. Remove them once every machine has opened the new version.

## Rename to Code Studio

- The repository and its folder are still called `orch-studio-v3`; `repository` in `Cargo.toml` follows them.
- Nothing puts `cs` on the `PATH`. Installed hooks and MCP clients call it by name, and the Coursier CLI uses the same one.
- MCP clients outside the app that were set up with `orch mcp serve` need the new command.
- The app still has its earlier icon.

## Needs a person

- Opening the app with real data after the storage change and the rename: projects, MCP sign-ins, vault keys (they move inside the macOS keychain), and conversations.
- Each stage with each installed CLI, and MCP sign-ins with real services.
- The browser tests (`pnpm run test:e2e`), updated and not run since the API was closed.
