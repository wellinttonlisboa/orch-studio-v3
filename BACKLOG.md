# Backlog

What was left for later, so that nothing is lost between refactors. An entry leaves this file in the change that solves it.

## Live agent output

Cards and conversations follow their agent and keep its runs. [t3code](https://github.com/pingdotgg/t3code) (MIT) is still the reference for what is missing:

- **Cursor and Kiro do not wait for a person yet.** Both speak the Agent Client Protocol, as Gemini and OpenCode do here (`dialogue/acp.rs`), so what is missing is mostly how each one starts: `cursor-agent acp`, and `kiro-cli acp` with the flags of its version. It has to be tried with the real CLIs, also how they refuse single MCP tools. Until then Kiro only writes text, and the fixtures of Cursor follow the documentation.
- **OpenCode tells the tokens of its last step only** when it waits for a person, with the whole cost. The usage shows as partial. A run that only reads still tells everything.
- **Gemini ignores MCP servers in a folder that it was not told to trust**, and says it only in its log. Trusting the folder for the person would also turn on the hooks of the repository, so the app does not. The screen should say it.
- **Requests that Codex can make and are refused at once:** more permissions for a turn, and forms of MCP servers. Its own question tool is still off by default in the CLI.
- Notices of the system cover the project that is open. An agent that waits in another project is only seen there.
- "Notify when automations fail" is in the settings and nothing uses it: a failed automation is not an attention item.
- Each message of a conversation sends the earlier ones again, up to 30,000 characters. The CLIs that wait for a person could keep the same session open, which costs less and remembers more.
- A conversation has no worktree: two agents may change the same project folder at the same time.
- When the app closes, its agents stop. What they did is kept, but a person has to start them again.
- A usage limit could offer to go on with another CLI, or to tell when the plan is back.
- Claude Code and Gemini tell what a command printed only when it ends.

## Text still written in the code

- The adapter for an unknown CLI is called "Generic Agent" in every language.
- `cs --help` follows the language of the terminal, because it shows before the app opens its settings. The other commands follow the language chosen in the app.

Answers of the MCP server (`cs mcp serve`) stay in English on purpose: agents read them, not people. So do the files that the app writes in the project, such as `release.md`, and the details of the log.

## Agents and runs

- Guided review looks for the stack at the root of the project only. A repository with one app per folder needs verification gates in the review stage, which run too.
- Skills go whole in the instructions of the agent. Claude Code and Codex could load them only when they need them.

## MCP

- The registry does not tell which remote servers ask for a sign-in, so the search only says that they may. The first test finds out.
- Servers published only as MCPB, NuGet, or with a secret in their arguments or address cannot be added from the registry: the screen sends the person to the manual form.
- A server added from the registry stays in the version that was reviewed. Nothing tells that there is a newer one.

## API and storage

- `shared/database/previous_storage.rs` imports what earlier builds stored, and `shared/previous_name` and the previous keychain service carry over the previous name. Remove them once every machine has opened the new version.
- **Scheduled routines never run by themselves.** They only run with "Run now": nothing looks at their time, and a cron of five fields is taken as "every minute". Turning them on starts commands that a person left there long ago, so it needs a decision first, such as asking about each one.
- Verification runs stay forever: the state of a card may depend on an old one.
- Going back to a copy of the database (`backups/` in the configuration folder) is done by hand, with the app closed.

## Rename to Code Studio

- The repository and its folder are still called `orch-studio-v3`; `repository` in `Cargo.toml` follows them.
- The app installs `cs` only on macOS and Linux. On Linux an AppImage runs from another folder each time, so the link has to be installed again.
- Hooks live in files of the project, which a team may share. When one person installs the command by another name, the hooks of the project change for everybody.
- MCP clients outside the app that were set up with `orch mcp serve` need the new command.
- The app still has its earlier icon.

## Needs a person

- Opening the app with real data after the storage change and the rename: projects, MCP sign-ins, vault keys (they move inside the macOS keychain), and conversations.
- The search in the MCP registry and the command of the terminal on a real computer: they were tried with recorded answers and a folder made for the test.
- Each stage with each installed CLI, and MCP sign-ins with real services.
- The browser tests (`pnpm run test:e2e`), updated and not run since the API was closed.
