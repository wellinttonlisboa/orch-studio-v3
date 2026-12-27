# Backlog

What was left for later, so that nothing is lost between refactors. An entry leaves this file in the change that solves it.

## Live agent output

Cards and conversations follow their agent and keep its runs. [t3code](https://github.com/pingdotgg/t3code) (MIT) is still the reference for what is missing:

- **Answers for more CLIs.** Claude Code and Codex wait for a person. OpenCode has a server (`opencode serve`) and Gemini has `--acp`, which could carry requests too; Cursor and Kiro were not checked.
- **Requests that Codex can make and are refused at once:** more permissions for a turn, and forms of MCP servers. Its own question tool is still off by default in the CLI.
- **Cursor and Kiro streams are not recorded.** Their fixtures follow the documentation; the other four were checked with the real CLI.
- An agent that waits tells it inside the app only. A notification of the system would reach a person who is away.
- Kiro has a JSON output in some versions. Read it when the installed version offers it.
- Each message of a conversation sends the earlier ones again, up to 30,000 characters. The CLIs that wait for a person could keep the same session open, which costs less and remembers more.
- A conversation has no worktree: two agents may change the same project folder at the same time.
- When the app closes, its agents stop. What they did is kept, but a person has to start them again.
- A card whose run failed stops asking for the person after the app starts again: only the runs of now are looked at.
- A usage limit could offer to go on with another CLI, or to tell when the plan is back.
- Running commands show their output only when they end: the readers do not ask the CLIs for partial output.

## Text still written in the code

Failures are codes already. These are contents that the backend writes in English and a screen shows as they are; each becomes a code plus its values, like the failures:

- Checks of the doctor and of the project doctor.
- Findings of the guided review and of the spec analysis, such as "Missing required artifact".
- Names of the rollout criteria and of its validation items.
- Titles of attention items ("Gate blocked: …", "Needs you: …") and summaries of automations.
- Titles and failure details of journal entries, including why a run failed.
- Default titles of the assisted exit, and the follow-up text of a hotfix.
- Names of the built-in agent roles.
- `request.missing_field` mentions the technical name of the field.
- About 50 texts are still in English in the Portuguese and Spanish catalogs: developer profile, appearance, agent profiles, skills, and quality numbers.
- Help of the command line (`--help`) and the messages of its argument parser, which come from clap in English.
- Texts of the desktop shell when the sidecar does not start.

Answers of the MCP server (`cs mcp serve`) stay in English on purpose: agents read them, not people.

## Agents and runs

- Skills picked in an agent profile do not reach the CLI.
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
