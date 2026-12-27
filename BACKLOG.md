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
- A usage limit could offer to go on with another CLI, or to tell when the plan is back.
- Running commands show their output only when they end: the readers do not ask the CLIs for partial output.

## Text still written in the code

- The adapter for an unknown CLI is called "Generic Agent" in every language.
- `cs --help` follows the language of the terminal, because it shows before the app opens its settings. The other commands follow the language chosen in the app.

Answers of the MCP server (`cs mcp serve`) stay in English on purpose: agents read them, not people. So do the files that the app writes in the project, such as `release.md`, and the details of the log.

## Agents and runs

- Guided review looks for the stack at the root of the project only. A repository with one app per folder needs verification gates in the review stage, which run too.
- Skills go whole in the instructions of the agent. Claude Code and Codex could load them only when they need them.

## MCP

- Search in the public MCP registry, besides the 26 recommended servers.

## API and storage

- `shared/database/previous_storage.rs` imports what earlier builds stored, and `shared/previous_name` and the previous keychain service carry over the previous name. Remove them once every machine has opened the new version.
- The database opens a connection for each operation, writes a whole run again every three seconds, never gives free space back, and has no copy to return to when an upgrade fails. SQLite stays; how it is used changes.
- The journal grows without a limit.

## Rename to Code Studio

- The repository and its folder are still called `orch-studio-v3`; `repository` in `Cargo.toml` follows them.
- Nothing puts `cs` on the `PATH`. Installed hooks and MCP clients call it by name, and the Coursier CLI uses the same one.
- MCP clients outside the app that were set up with `orch mcp serve` need the new command.
- The app still has its earlier icon.

## Needs a person

- Opening the app with real data after the storage change and the rename: projects, MCP sign-ins, vault keys (they move inside the macOS keychain), and conversations.
- Each stage with each installed CLI, and MCP sign-ins with real services.
- The browser tests (`pnpm run test:e2e`), updated and not run since the API was closed.
