# Backlog

What was left for later, so that nothing is lost between refactors. An entry leaves this file in the change that solves it.

## IDE package

- **Chat IDE (Phase C2).** The Agent tab still hosts the current card journey and sessions. Mockups 08 and 09 replace that with the Chat IDE.
- **Board, split panes, Chat|Terminal PTY, inline review, and file tree (Phase D).** Center tabs host the current board. Board columns stay the current stage columns until Compozy lands. The mockup split of Chat beside Diff is not in this shell yet.
- **IDE integration, empty states, and remaining light/dark polish (Phase E).**
- **Card ids stay the short project ids** such as `SP-131`. The mockups show `CARD-412`.
- **New request Card copy** says “Starts at Specify · appears in Waiting” so Specify is not read as a board column.

## Live agent output

Cards and conversations follow their agent and keep its runs. [t3code](https://github.com/pingdotgg/t3code) (MIT) is still the reference for what is missing:

- **Grok Build and Kiro do not wait for a person yet.** Both speak the Agent Client Protocol, as Gemini and OpenCode do here (`dialogue/acp.rs`), so what is missing is mostly how each one starts: `cursor-agent acp`, and `kiro-cli acp` with the flags of its version. It has to be tried with the real CLIs, also how they refuse single MCP tools. Until then Kiro only writes text, and the fixtures of Grok Build follow the documentation.
- **OpenCode tells the tokens of its last step only** when it waits for a person, with the whole cost. The usage shows as partial. A run that only reads still tells everything.
- **Gemini ignores MCP servers in a folder that it was not told to trust**, and says it only in its log. Trusting the folder for the person would also turn on the hooks of the repository, so the app does not. The screen should say it.
- **Requests that Codex can make and are refused at once:** more permissions for a turn, and forms of MCP servers. Its own question tool is still off by default in the CLI.
- Grok Build and Kiro hear the earlier messages again with each new one, up to 30,000 characters. The other CLIs go on with their own session. When one of them does not know what was said, because it came later to the conversation or lost its session, the same limit counts.
- Only Claude Code and Codex sum a conversation up when the person asks. Gemini and OpenCode do it by themselves, and take no order for it through their protocol.
- The summary for another conversation is written by the CLI of the conversation. When its plan has no tokens left, the person writes it, or changes the CLI in the same conversation. The new conversation does not link back to the first, and the messages that wait in the queue stay there.
- Whether a CLI takes images is known, and whether the model it uses does is not. OpenCode tells a model without them that there was an image.
- An attachment is only told by its name in the parts of the conversation that a CLI has to read again, for example after a change of CLI. The files of a message that was rewound, or taken out of the queue, stay on disk until the conversation is deleted.
- Nothing looks for credentials in the text of a terminal, or inside a file: only the name of a file raises the question.
- The queue of a conversation goes on only while the app is open. After it opens again, a person sends the next message.
- Grok Build and Kiro do not tell how much of the context window is taken.
- A separate copy is offered only when a conversation begins. One that already works in the folder of the project is told about the other agent and stays there.
- Joining a copy with the project does not run the tests on the result before it goes: the agent only reads while it proposes, and the changes arrive without a commit for the person to try. A conflict in a picture shows its size, and not the picture.
- Agents work only while the app is open. It asks before it closes, but none goes on in the background.
- A reminder that the plan is back needs the app open, and the time that the CLI told. A limit without a time offers only another CLI.
- Claude Code and Gemini tell what a command printed only when it ends.

## Memory of a project

- **The limits of `SubjectReader::is_same` are not measured with real use.** They came from what is published about each model. Take some real projects, look at what is found and what is left out, for each of the three readers, and correct the numbers.
- **The words of a CLI were not tried with a real one.** Look at what each CLI answers, at how much of the plan a project with many documents takes, and if the screen should tell that before it begins.
- What a CLI spends to tell other words is not in the usage of the project. Claude Code keeps it in its own history, so it counts as used outside of the app.
- An agent that proposes a memory could tell its other words in the same answer, and no CLI would be asked for them later.
- The real download of the model and the calls to OpenAI and Voyage were only tried against a server of the tests.
- A text that changes outside the app is read for its subject only after a search, a conversation, or a visit to the Knowledge screen.
- The model of this computer uses only the processor. The graphics of a Mac would make a big project ready sooner.
- **The vectors go in SQLite, in `knowledge-index.db`, and are compared in Rust.** Tried on 2026-12-27 with Turso 0.8.4 and the schema of the app: 20,000 vectors of 384 numbers take 14 ms here and 19 ms there. Turso opens a file for one process only, unless an experimental mode is on, and `cs` works beside the app; it has no FTS5, and it broke the indexes of a file that has a table of FTS5 without an error. It may be looked at again when many processes are not experimental there. `sqlite-vec` works too, for when one project grows too much for this.
- How much an agent is reminded of is fixed, at 8,000 characters. It could be a part of its context window, chosen in the settings.
- An agent that sums itself up in the middle of a run, before 80% was seen at the end of one, does not tell what it learned first. Grok Build and Kiro never do it by themselves, because they do not tell how full they are.
- What an agent told and has a credential is left out without a notice.
- What was kept without asking is only told apart by where it came from.
- A search of an agent was not tried with the real CLIs. Look if they use it at the right moments, and correct the description of the tool.
- A PDF with only pictures of paper is not read: that needs a program that recognizes letters. The old format of Word (`.doc`), sheets, and slides are not read either.
- A search without an answer stays in the list after the project says it in other words, until an agent asks the same again or a person takes it off.
- A delivered card that changes is read again at each search, with its two documents. A project with thousands of them may need a date to compare.
- A card does not show what its agent was reminded of. The page of the memory tells that it was.
- An automation is not reminded of anything.
- A search does not mark the words that it found, and a document in it does not open.
- Memories from before have a title and a content, and still read. `StoredMemory` may lose these two fields when no project has them. The old names in `rag_exposure.json` are there for the same reason.
- A memory that nobody uses for a long time stays. Nothing offers to forget it.

## Updates of the agent CLIs

- An agent that starts in the moment when its CLI is being updated may fail: only the ones that already work are waited for. While new ones keep starting, the update waits.
- A person who uses the CLI in a terminal is not seen, inside or outside of the app.
- Only the update of Homebrew was looked at with a real installation of Claude Code, and the question of Grok Build. npm, pnpm, Bun, and the updaters of the others follow their documentation. WinGet and Scoop are not known, and mise, Volta, and asdf only give the command.
- A cask or formula that is not in the public list of Homebrew shows no answer.
- Closing the app stops an update in the middle, and nothing asks before.
- `cs` does not show or make updates.

## Health of a project

- The file with an error, and the folder that moved, have their buttons only in the desktop app. In the browser the text says what to do.
- A folder that moved keeps the worktrees of its cards where they were, and Git may ask to repair them.
- The error of `project.toml` tells the line, and not what is wrong in it: the reader says that only in English.

## Text still written in the code

- The adapter for an unknown CLI is called "Generic Agent" in every language.
- `cs --help` follows the language of the terminal, because it shows before the app opens its settings. The other commands follow the language chosen in the app.

Answers of the MCP server (`cs mcp serve`) stay in English on purpose: agents read them, not people. So do the files that the app writes in the project, such as `release.md`, and the details of the log.

## The flow of a card

- The checks of a card do not run by themselves: the card says which one comes next, and a person starts it. Nothing notices that a document was corrected by hand after the analysis.
- An answer to a question of the checklist is written in the spec by a person. It could be asked in the list, for an agent to write it there.
- The six stages, the three checks, the prompt of each task, and the findings of the review were not tried with the real CLIs. Look if each one tells its findings as asked, and what it does when a card has many tasks.
- Two agents never work at the same time in one card. With one run for each task, the ones marked `[P]` go to one agent together. Several agents would need a copy for each, a way to join them, and a screen that shows more than one.
- One run for each task is picked again each time the card is opened, and the app forgets the line when it closes: the person starts the next task.
- `file_board_repository.rs`, `labels_of_types.rs`, and `stored_stage.rs` read the types and the nine stages of the files from before. They may go when no project has them.

## Agents and runs

- Guided review runs the commands of every app, also of the ones that the card did not touch.
- The words that tell of the skills (`ON_DEMAND`) were tried with real models in Claude Code: Sonnet read the right ones, and Haiku did 23 times in 24. Codex was only tried against a model that answers from a script.

## Panels around the page

- Terminals end when the app closes, with what works in them. The app asks only about agents.
- On Windows nothing tells which program works in a terminal, so it closes without asking.
- The tab "Linked to the card" has the issue and the merge request, and not yet the conversations about the card.
- The changes of a card in the panel at the right are the ones of the run on screen, and not of its whole branch.
- A terminal cannot be searched, renamed, or moved.

## MCP

- The registry does not tell which remote servers ask for a sign-in, so the search only says that they may. The first test finds out.
- Servers published only as MCPB, NuGet, or with a secret in their arguments or address cannot be added from the registry: the screen sends the person to the manual form.
- A server added from the registry stays in the version that was reviewed. Nothing tells that there is a newer one.

## API and storage

- The time of a routine that passed while the app was closed or the computer slept is lost on purpose. Nothing tells which ones were missed.
- `shared/database/previous_storage.rs` imports what earlier builds stored, and `shared/previous_name` and the previous keychain service carry over the previous name. Remove them once every machine has opened the new version.
- Verification runs stay forever: the state of a card may depend on an old one.
- Going back to a copy of the database (`backups/` in the configuration folder) is done by hand, with the app closed.

## Settings

- `move_team_settings` takes hooks, verifications, and labels of projects from the database to `.code`. Remove it, with the tables, once the projects of today were opened.
- A hook that waits for a person and that does not stop the stage is passed over without a line in the history of the card. Only the settings and the status bar tell.
- The general sections of usage, permissions, CLIs, devices, and updates still have the panels of before, not the rows of the others.

## Issues

- The app does not write in Redmine: state, comments, and hours of an issue do not follow its card.
- The agent does not see the attachments of an issue. The screen only lists them.
- Textile and Markdown of Redmine show as plain text.
- Only Redmine. `IssueTracker` is where another tracker comes in.
- A list that was read is lost when the app closes, so without the network it begins empty.
- Tried with a server that answers as Redmine does, not with a real one, nor with the ones derived from it.

## Merge requests

- Joining a branch that conflicts with what is in GitLab is done in the terminal of the card.
- What may have a credential is told by the name of the file alone. Its content is not read.
- The app notices that somebody else sent commits to the branch only when it sends, or after a fetch.
- When the project is a folder inside of a repository and the person opens the branch of a card there, the app does not find it, and the folder of the card cannot be made.
- The folder of a card begins without what Git does not keep, as `node_modules` and `.env`, so the agent may have to install the dependencies first.
- In a project that is a folder inside of a repository, hooks and verifications still run at the top of the folder of the card, while its agents run in the place of the project.
- Answering, approving, resolving, and merging are done in GitLab.
- The key or `glab` need an address like the one of the remote. A server under a folder (`https://example.com/gitlab`), or whose SSH has another name, is not found.
- Only GitLab. `MergeRequestHost` is where GitHub comes in; until then a project from there keeps the assisted exit, with `gh`.
- A change that GitLab leaves out for its size, and a merge request with more than a thousand files or conversations, are not shown whole.
- Tried with a server and a `glab` that answer as the documentation says, not with real ones.

## Projects

- The page of the projects could also tell of each one: what it cost in 7 days, with an order by it; the separate copies that agents have open and the commits that were not sent; and the memories that wait for a review.
- Removing a project from the list leaves its cards, conversations, and usage in the database. Nothing shows them and nothing cleans them.
- The name, icon, and pin of a project do not follow the person to another computer.
- The actions of the person for a project that left the list stay in `project-actions.json`, and come back when the folder is added again.
- A preparation has 20 minutes and no choice for it. The copies made before this feature are not prepared.
- When a preparation that nobody trusted yet stops a card, the message sends the person to the settings. Only a new conversation asks on the spot.
- On Windows the app does not know whether an action still works, so running it again types it again.

## Usage

- **The prices are refreshed by hand:** `crates/infrastructure/src/usage/prices.json` needs a new copy of the ones of LiteLLM when models change. The screen shows its day.
- **Old runs of Claude Code may count twice** when the history of the CLIs is read: the ones that the app forgot before it kept the usage have no run to be compared with, and count as work outside.
- **Work in the separate copies** of a project, made with a CLI outside of the app, shows under other folders.
- **Gemini, Kiro, and OpenCode** tell no limits, and their own history is not read.
- **The account of Grok Build is asked as its CLI asks it**, which nobody documents. When a version of it changes the questions, the screen says that the account did not answer.
- A login of Grok Build that is tied to a key of the device (DPoP) is refused as if nobody were signed in.
- The slug of Grok Build is still `cursor_cli`, in the database and in the settings.

## Rename to Code Studio

- The repository and its folder are still called `orch-studio-v3`; `repository` in `Cargo.toml` follows them.
- The app installs `cs` only on macOS and Linux. On Linux an AppImage runs from another folder each time, so the link has to be installed again.
- Hooks live in files of the project, which a team may share. When one person installs the command by another name, the hooks of the project change for everybody.
- MCP clients outside the app that were set up with `orch mcp serve` need the new command.

## Needs a person

- Opening the app with real data after the storage change and the rename: projects, MCP sign-ins, vault keys (they move inside the macOS keychain), and conversations.
- The search in the MCP registry and the command of the terminal on a real computer: they were tried with recorded answers and a folder made for the test.
- Closing the app with agents at work, on a real Mac: the dialog was tried in a browser with a stand-in for the desktop.
- Each stage with each installed CLI, and MCP sign-ins with real services.
