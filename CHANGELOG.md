# Changelog

All notable changes to Code Studio (Orch Studio until the rename below) are documented here in English.

## [Unreleased]

### Added

- **Shell v3 F1 chrome and stacked-panel navigation.** The desktop frame is a 36px title bar with the restored wordmark, back and forward, and the sidebar toggle. The 40px rail is Needs you, Overview, Workspaces, Mission Control, Board, Docs, and More, with Settings at the bottom and no vertical active bar. The 280px sidebar is a Workspaces tree. Selecting a card keeps the list visible and opens a Linear-style slide-over. Esc closes the top panel. History restores on relaunch. The right panel is 350px with icon tabs. Shared presentation pieces cover the card row, empty state, panel header, status dot, stage badge, icon button, model and effort picker, and access picker. A catalog test fails on duplicate component names, unused presentation components, and unused desktop i18n keys.

- **IDE integration, empty states, and light/dark polish.** Mission Control, Needs you, Registry, and Initiatives open from the rail, overflow, ⌘K, and deep links. Empty Git, terminal, file tree, Chat IDE, Needs you, and sidebar surfaces use the shared empty-state pattern. Shortcuts are listed in ⌘K and Settings. The sidebar and transcript stay virtualized for large workspaces.

### Removed

- Editor tabs, the tab store, the old title-bar New request control, TopBar and SideNav remnants, the workspace usage footer, and the previous empty-state, model-select, request-model, and permission-picker copies.

### Changed

- `/initiatives` lists initiatives as a page instead of opening Mission Control.

### Fixed

- The Chat IDE composer stays at the bottom of the Agent tab, the streaming line stays above it, the latest edit shows its diff rows, the execution plan lists every task, inserted mentions are chips, Needs you opens the inline approval, the status bar counts a running card agent, and Homolog and Production keep the human-gate badges.
- Chat IDE rows keep the measured height of each card, the streaming line follows the last item, and a thought or the context meter shows the duration and the window the run told.
- Concurrent first opens of a new `code-studio.db` wait out the WAL journal-mode race instead of failing with `database is locked`.
- Asking a CLI for its newest version waits when Linux reports the program busy because another process still has the file open for writing.
- Creating a card while the board is still loading reloads the board and worktree status, so the new card and its branch chip appear.
- The catalog under `components/ui` stays on the C2 shadcn baseline. Compozy column tokens live in the board feature slice. The five board columns share the editor width at 1024px. The Chat | Terminal split shows a single-file diff header, wrapping inline notes, and the relative worktree path.

### Added

- **Board, split panes, Chat | Terminal, inline review, and file tree.** The board tab is `Board · <project>` with Compozy columns Needs you, Working, Waiting, In review, and Done. Column assignment is derived on the backend; Needs you wins over running work, and merging a pull request does not finish a card while Homolog or Production is pending. The editor splits right or down, and any tab can move to the split. Chat | Terminal opens a real PTY in the card worktree. Inline review notes queue into the Chat IDE follow-up list. The Files tab shows the worktree tree with git decorations and a read-only Shiki viewer.

- **Chat IDE.** The Agent tab opens `/board/$cardId?view=chat`: a virtualized transcript of the card run, collapsible tool cards, an execution plan synced with the card tasks, an inline approval that is the same request as Needs you, and a composer with `@` mentions, `/` commands, model and effort, and a follow-up queue. `/board/$cardId` still opens the card journey. Follow-ups are stored in `card_follow_ups` and go in order when the run ends. Start-run HTTP accepts `model_id`, `reasoning_effort`, and `permission_ceiling`.

- **IDE shell.** The desktop frame is the approved editor shell: title bar with search and New request, a six-icon rail, a virtualized Workspaces & Cards sidebar, editor tabs, a right inspector with the Stage pipeline, and a worktree status bar. Knowledge stays on the rail. Registry and Initiatives stay in overflow and ⌘K. `/initiatives` opens Mission Control. Pipeline data comes from `GET /api/projects/{id}/cards/{card_id}/pipeline`.

- **Git panel per card worktree.** `/git` opens staged, unstaged, and untracked files of the card worktree, with stage, unstage, discard (destructive confirm), commit, amend, commit and push, push, pull with rebase, fetch, and sync. Ahead and behind count against the base. Create or open the pull request through the existing host. Diffs use `@pierre/diffs` and Shiki in unified and split layouts. Branch switch stays off: the card owns the branch. HTTP and `cs card git status|stage|unstage|discard|commit|push|pull|sync|pr` share the same use cases. The activity bus publishes status, commit, push, and pull-request events so board `+N −N` chips and the status bar update live. `/changes` remains the project-level git view.

- **Worktree per card from creation.** Every card gets its own git worktree and branch at Specify: short id such as `SP-131`, branch `card/<short-id>-<slug>`, folder `.code/worktrees/card-<short-id>`. Board cards show the branch chip and `+N −N` or Clean. The board header chip **Worktree on create** defaults to on. Copy-on-write of `node_modules` and `target` is optional and off by default. When a card is merged or Done, Needs you asks before the worktree is removed; dirty folders need a destructive confirm. Existing cards without a folder receive one on the next open. `cs card worktree status|create|remove` and the matching HTTP endpoints share the same use cases.

- **Initiatives.** A workspace groups projects. New request can dispatch an Initiative: the planning agent drafts a shared contract, Needs you asks for approval, then one child card per repository runs in waves. Consumers mount the producer worktree read-only. Mission Control groups the child runs and counts the initiative as one item. Stop all keeps worktrees and Draft PRs. Cancel rolls back after confirmation. `cs workspace` and `cs initiative` share the same use cases as `/api/project-workspaces` and `/api/initiatives`.

- **Central registry.** Git registries layered Organization, User, and Workspace, plus local Project overrides, resolve skills, rules, hooks, workflows, and profiles by slug. The Registry page and `cs registry` add, list, sync, pin, override, trust, and materialize. `.code/registry.lock` pins url, ref, and commit. Sync previews incoming commits, a grouped diff, and the lockfile. Executable items stay untrusted until Approve & trust. Materialize writes `.claude/`, `.cursor/rules/*.mdc`, and a marked `AGENTS.md` section without clobbering user text.

- **Additional roots reach every agent run.** Card, Chat, and Quick task dispatches, including Mission Control and queued requests, mount `[workspace.additional_roots]` from `.code/project.toml`. Claude Code and Grok Build receive `--add-dir` for each root. A root is read-only unless `read_only=false`. Claude denies edits on a read-only root.

- **Activity is an event bus.** `GET /api/events/activity` publishes monotonic ids, keeps recent events, resumes with `Last-Event-ID` or `?after=`, and sends heartbeat comments. Mission Control, Overview, and the Inbox follow that stream.

- **Mission Control shows every project live.** A rail item after Overview opens the page: what needs you, what is running, the queue, the projects, the capacity of each agent, today's usage by project, and what finished today. Open on a run shows a preview without switching the project that is open. *New request* (`⌘⇧N`) dispatches a card, a chat, or a quick task to any project. When the plan of the chosen agent is above 90%, the request waits and starts when the plan is below 90% or at reset.

- **New request is a composer.** The dialog asks what the agent should do, with Card, Chat, or Quick task, a searchable project list, and the agent, model, effort, and permission. Chat needs a commit for the isolated copy: Send stays off and the composer says so, and the draft stays. A card that starts appears as *Card created*, and a chat or a quick task opens the preview. The work type cards are left-aligned, the dialog stays tall with the input at the bottom, and the preview status follows the run until it is *Finished*.

### Changed

- **Overview is the project that is open.** The greeting, what needs you, what is running, how to begin, the project, the agents and their plan limits, today's usage, and what ended today replace the old numbers and the 7-day spend chart. Today's usage is counted by the hour from local midnight, and Overview and the ended list can keep one project.

- **Overview and Mission Control follow the approved screens.** Grok Build shows its mark, an approval that waits uses the shield, today's usage is a smooth hourly curve, and the 7-day cost sparkline ends in a dot.

- **Mission Control filters are underline tabs.** The summary line and the pill buttons are gone. All, Running, Needs you, Queued, and Finished sit on a full-width row with count badges. Header links such as See usage and Open Mission Control no longer carry a trailing arrow.

- **Mission Control Needs you matches the Inbox, in every project.** A fresh folder with no Git, board, or agent rules now counts each health finding, and pending approvals, questions, clarifications, the attention queue, and permission requests. All is running + needs you + queued + finished today.

- **Project status follows Doctor health.** Mission Control and Overview show an amber count such as *4 health issues* when Doctor still has fail or warn findings. Usage today by project, when nothing was used, shows the existing empty usage text.

- **Mission Control project rows use the same outline buttons.** *+ Request* and *Open board* share the same height and padding. *Open board* switches to that project and opens its board.

- **Usage today by project matches the header.** The cards and the total come from the same day. The empty text shows only when that total is zero.

- **Mission Control says *Every project, live* under the title.** The line sits below *Mission Control*, and *+ New request* stays on the right of that block.

- **Overview Usage today uses the same empty text.** When today has no consumption, Overview shows *Nothing was used in this period* instead of an empty chart. The 7-day sparkline and *See usage* stay in the header.

- **Mission Control keeps one activity stream.** Every zone that follows the agents at work shares the same stream, so the page can still ask the server for a request.

- **Needs you uses an Inbox, and goes to the place that waits.** The rail and the expanded sidebar share one destination: health findings open Project health with the problem rows highlighted, board items open the card or the Needs you column, and mixed sources open a chooser. The expanded sidebar is 256px wide.
- **Projects and Overview when you have no project yet.** The three ways to start — open a folder, clone from GitHub, and prepare a folder — share the same compact horizontal cards on both screens, with a centered empty state on Projects and a refined page header. The add-project menu stays hidden until at least one project is registered.

### Security

- **OpenCode asks before it runs a command.** Its commands have no sandbox, so an agent that may change the project now asks you first, and one that only reads cannot run any. Before this both ran whatever they wanted, also an agent limited to reading.
- **Agent runs respect the permission ceiling:** card runs and auto-fix now pass the ceiling of the stage's agent profile to the provider CLI (sandbox, permission mode, or trusted tools). Before this the ceiling was stored and never applied.

- **Local API closed by default:** every call now needs a session token or a paired device token, on loopback too. Requests from untrusted web origins or with a `Host` that is not this machine are refused, and CORS answers only the origins given with `--allow-origin`. Before this, any site open in a browser could read projects and start a terminal through the API.
- Electron creates one token per launch, pipes it to `orch serve --token-stdin`, and adds it only to the calls of its own page; the window can no longer navigate to another site.

- **MCP credentials stay out of project files:** typed values go to the vault and the server file only points at them; a value that looks like a credential in the open is refused.
- **A hook or a verification that comes with the repository does not run by itself.** It waits until you read the command and let it run on this computer, and again if the command changes. The status bar says how many wait. One that may stop a stage stops it meanwhile.
- Agents only get MCP servers that a person tested on this machine with their current settings, so a server that arrives or changes through the repository starts nothing by itself.

### Added

- **Conflicts of a separate copy are solved in the app.** When the project changed after the copy was made, *Bring to the project* used to stop with an error. Now it says which files changed on both sides, and you ask the agent of the conversation or decide yourself, place by place: one side, both, or your own text. The agent only proposes, and nothing goes to the project before you accept it. The project changes once, in the end, with every file or none. If you leave in the middle, your choices wait for you, and a place that changes again in the project asks for a new one.
- **One run for each task.** In the implementation, *One run for each task* gives each task an agent of its own, with a clean memory. The next one begins when a task is done, tasks marked `[P]` that touch different files go together, and it stops at the first one that is not done, for you to look.
- **The guided review looks at each app.** In a repository with one app per folder, the tests, the linters, and the types of each one run in its folder. Before this only the root counted, and nothing ran.
- `@` finds the files of the separate copy where a conversation works. A file that is only in the folder of the project no longer stops the message: the agent gets it and is told where it is.
- **Agents read a skill only when they need it.** Claude Code and Codex get the name and the description of each skill, and open the ones that have to do with the task, so many or long skills no longer fill their memory or stop the run. A skill without a description still goes whole, and so does every skill in the other CLIs, and in Codex when it asks for each permission.
- **Skills of Claude Code, Codex, and other agents.** The ones in `.claude/skills`, `.agents/skills`, and `.codex/skills`, of the project and of the computer, show in the app and can be picked. The app never changes them: saving one makes a copy of yours, with its scripts and references.
- **Skills of plugins.** The ones that the plugins of Claude Code and Codex bring show too, as `plugin-skill`, while the plugin is on. The plugins that Claude Code has on for one project show in that project, and the ones that a project turns off do not. An agent with a skill of one that is off does not start there, and says why.
- An agent finds the scripts and references that come in the folder of a skill.
- Deleting a skill takes its whole folder away, and the screen asks before.
- In a project, the Skills screen tells which skills are of the computer. Deleting one there said nothing and did nothing: now it is done in Global, and `cs skills delete` says when there was nothing to delete.
- The Skills screen and `cs skills list` tell which skills cannot be used, where they are, and what to correct.
- The agents of a project can pick the skills of the project too. Only the ones of the computer showed.
- **The three checks of spec-kit.** `checklist` asks whether the requirements are complete and clear, and only a person ticks each one. `analyze` compares the spec, the plan, the tasks, and the constitution, and leads each conflict to the document where it is solved. `converge` compares the code with the documents, and what is missing becomes a new task, up to three rounds. A large card asks for the three, a medium one for the last, and you can run any of them in any card. The agent that checks cannot change anything else.
- The code asks before it begins when a requirement of the checklist has no answer.
- A project that keeps its parts in folders, as `apps/web`, tells what each one is written with.
- **The health of a project says what to do, and does it.** Each problem has a button: the app creates the rules for the agents, the constitution, the `.code` folder, or the Git repository, one at a time or all together, and what exists never changes. For the rest it takes you there: choose the base branch, find a folder that moved, open the file with the error at its line, or see the MCP servers and the agents.
- **A card follows spec-kit in six stages:** Specify, Plan, Tasks, Implement, Review, and Release. The agent writes the documents of [spec-kit](https://github.com/github/spec-kit), each one with its own model: `spec.md`, then `plan.md` with `research.md`, `data-model.md`, `contracts/`, and `quickstart.md`, then `tasks.md`. A problem to solve goes the same way: the spec says how it happens, why, and the test that proves it.
- **You read what the agent gets for each task**, put together from the documents, and add guidance of your own to it. What you add stays beside the tasks and goes to every agent that works on them.
- **A code review with findings that you can answer.** Another agent reads the changes and tells each problem with its severity, file, line, and a suggestion. Fix one, fix all that stop the approval, or leave one out and say why. Agents correct on their own three times at most, and the verdict is always of a person.
- **The labels and the size of a card change in its panel at the right.** The size says what you approve: a small card has its spec and plan approved together, a medium one apart, and a large one also what the agent gets for each task. It cannot change after the last of these approvals.
- **One window to open, clone, or prepare a project.** The three look the same: the folder with its button inside, what was found or will be created, and the name of the folder, that you can change. The folder is looked at by itself, and each problem shows in its field.
- **What is done with new projects is in the settings.** Preparing after a clone, and creating the Git repository when there is none, are chosen once for every project in Settings › General › New projects. Opening a folder never changes what is in it.
- **New versions of the agents, and a button to update them.** The overview and the Agents screen say the version of each CLI, how it was installed, and if there is a newer one. The update uses the same way: Homebrew, npm, pnpm, Bun, or the updater of the CLI itself. It waits for the agents that work with that CLI to finish, shows what the command writes, and says why when it does not work. When it is not known how a CLI was installed, the app only gives the command. The versions are asked from Homebrew, npm, Anthropic, or the CLI, at most once an hour or when you ask.
- **A new page for the projects.** One search finds them by name, folder, branch, or technology, and suggests filters while you write. There are filters for Git, technology, and when each one was opened, shortcuts to the ones that wait for you or have an agent working, and four orders.
- **Answer from the page of the projects.** Questions, permissions, approvals, and failed runs of a project open over its card, and are answered there.
- **Each project tells more:** what happens now, the cards of each stage and the agents that work on them, its health, and what it is written with. The list is a table that you put in order by its titles.
- **Open goes where you want:** the board, Git, a terminal, or a new conversation that begins with what you write there. A project that is not prepared can be prepared and opened in one click.
- One button adds a project: open a folder, clone, or prepare.
- **The lists of the overview open short.** What waits for you, who works, and what ended today show five rows and how many there are, and ten more each time that you ask.
- **The overview greets you**, with the day and the project that is open. The name is the one of your profile in the settings, or the one that Git signs with.
- **The overview grows with the work.** Without a project it shows the ways to have one and the agents. A project where nothing was done yet shows how to begin. With work come the numbers, what waits for you, and the activity, and the cost by day takes the whole width further below, only when there is some.
- **An overview that says what to do.** The first screen shows what waits for you, who works, where each project stands, what ended today, the cost by day, every limit of the plans, the sprint, and the next routines, of all projects together. Without a project it shows the ways to have one.
- **What Grok Build spends is in the usage.** It was called Cursor before. Its tokens, cost, and plan limits come from the account that its CLI is signed in to, without a key. Only what the CLI asked counts: the editor, the Grok Bot, and the agents in the cloud use the same account and are left out. The limits are of the whole account. It is read after the same yes as the history of the other CLIs.
- **Merge requests of GitLab.** The new screen lists the ones of the project, yours, the ones that wait for your review, and the ones that went in, each with its pipeline, approvals, open conversations, and card. The code opens here, with each conversation of the review under its line.
- **The card knows its merge request** by the name of its branch, and opens one with the title, the description, and the issue already filled in. You see what goes along and what has no commit before anything is sent.
- **Ask the agent to solve the review or the pipeline that failed.** It works in the branch of the card, and gets what people wrote or the end of the log. It does not commit, push, or answer in GitLab.
- **Projects have a face.** Give a project a name, and an icon with letters, an emoji, or a picture, only on this computer. Pin the ones that you use most. The page of the projects says in each one who waits for you, who works, and what to check, and the name at the top of the app opens the others.
- **A memory for each project.** Write what is good to know, as a decision, a how-to, a caution, or a fact, for the team, in Git, or only for you. When a conversation or a card begins, its agent gets what has to do with the request, and nothing when nothing does. The conversation shows what it remembered, and each memory says where it was of use. A text that looks like it has a password or a key is refused. In the settings this can be turned off, in general or in a project.
- **Agents propose what they learned.** When the context of a conversation is nearly full, and when an agent ends a stage of a card, it tells what is worth to know the next time. You correct, keep, or discard each thing, in the conversation or in the Knowledge screen, and only what you keep reaches other agents. What says the opposite of a memory shows both, to choose. You can also ask for it at any moment in a conversation. The settings can keep everything without asking, only for you, or turn it off.
- **Documents of the project go to the memory too.** Choose the folders and files that agents may get parts of. What changes in them is taken in by itself. PDF and Word files are read as well, a few at a time, and each part says of which page or title it is. The screen shows how far it is, and which files have nothing that can be read.
- **What agents did not find.** The Knowledge screen lists what they looked for and the project does not say, with the card or the conversation where it happened. Answer it once, and the next agents know.
- **Search by subject.** The search and the memory of the agents also find what says the same in other words. You choose how, in general or in a project. A CLI that is installed downloads nothing: it reads each text once, with its smallest model, and notes other words for the same subject. A model on this computer downloads once and keeps the texts here. OpenAI or Voyage, with your key, get the memories, the delivered cards, the chosen documents, and what is searched. Nothing is downloaded or sent before you choose, and a text that looks like it has a credential never goes out. When the choice cannot work, the screen says why, and the search goes on with the same words.
- **Installers** for macOS (Apple and Intel), Linux (AppImage and deb), and Windows come out of the same release, each with the program of its own system.
- **Agents search while they work.** Besides what they are reminded of at the beginning, they can look for what the team decided, how things are done, and what was planned before, whenever a doubt comes up. The conversation and the card show what was searched and found. Turn it off with the memory, in general or in a project.
- **Delivered cards are known too.** What was asked for in each one, its specification, and its plan are found by the search and by the agents. A result opens the card.
- **One search** over memories, decisions, documents, and delivered cards, in the Knowledge screen, in `cs knowledge search`, and for other tools through `cs mcp serve` (`knowledge_search`).
- **Actions of a project.** Give a command a name, an icon, and a shortcut (`Alt+1` to `Alt+9`), and run it from the top of the app or from the card of the project. It works in a terminal of its own at the bottom, with a button to stop it; running it again goes to the same terminal. An action is of the team, in `.code/actions.json`, or only yours. A command that came with the repository runs only after you read it and trust it, and asks again when it changes.
- **Copies ready to work.** An action may run when a copy is created: the separate folder of a card or of a conversation is prepared before its agent begins, in sight as any other command. When it fails, the agent does not start and you see why.
- **Archive a project** to take it out of sight without losing its cards, conversations, usage, or files. Its routines stop until it comes back. Removing a project from the list now asks first.
- **Go on in another conversation.** From the context window or the menu of a conversation, the agent writes a summary, only reading. You read it, change it or write your own, pick any CLI, and a new conversation begins with it. The separate copy of the project goes along. The first conversation stays.
- **Attachments in the messages of a conversation.** Write `@` to mention files, folders, cards, and issues, and `/` to use a skill: the agent gets what is inside, as it is when the message goes, and not only the name. Paste, drop, or pick images and text files; select lines of a file or a piece of a terminal and attach them. Before the message goes, the screen says which file cannot go, asks about one that may have a credential inside, and warns when the CLI takes no images. What was attached stays with the message, also in the queue, and is deleted with the conversation. Images reach Claude Code, Codex, Gemini, and OpenCode.
- **A queue of messages in each conversation.** What you write while the agent works waits, and goes when it ends, one message at a time, with the CLI and the permission of when you wrote it. You can change, move, and take out what waits, or send it at once, which interrupts the agent. After a failure, or when you stop the agent, the queue waits for you. It stays there when the app closes.
- **The context window of a conversation.** A ring beside the send button says how full the memory of the agent is, and a click shows what takes it. From 80% on, a notice offers to sum the conversation up, with Claude Code and Codex. The size is only shown when the CLI tells it.
- **Conversations go on with the session of their CLI.** The agent remembers what it read and did, and each message costs less, because the earlier ones do not go again. When the CLI lost the session, or another CLI comes in, the app tells it what was said. Going back to a checkpoint also takes what was undone from the memory of the agent.
- **Commit and send from the card.** When the agent ends, the card says what is only on this computer. You pick the files, see what changed in each, write the message, and send. The commit is in your name and goes through the checks of the repository; when one refuses it, the agent can solve it. Files that may have a credential begin left out.
- When somebody else sent commits to the same branch, the app asks you to bring them first. It never overwrites what is in GitLab, and a conflict leaves everything as it was.
- The app enters through `glab`, whose key it never sees, or with a key of yours that stays in the vault and only goes to the server it was given for.
- **Issues of Redmine become cards.** The new Issues screen lists the ones of the project, with search and filters, and one click turns an issue into a card with its title, description, and type. The card keeps the link, and the agent that refines it also reads the comments. When the issue changes later, the card stays as it is, shows what changed, and you decide. The app only reads Redmine.
- The address and the project of Redmine go to the team through Git. Your key stays in the vault of this computer and only goes to the address that you confirmed, also when the address changes in the repository.
- **Settings for each project.** A project follows the general settings and changes only what it needs: the agent, the permission, and the separate copy of new conversations, the agent of each stage, Git, and the notices. What it does not change follows the general ones also when they change later. In general, each setting says which projects use another. Search finds a setting in both places.
- **What the team shares goes to Git:** the agents of the stages, Git, verifications, hooks, and labels stay in `.code`. What is personal stays only on your computer. The ones that you already had go to the files when the app opens, if the project was prepared.
- **The names of the branches** follow a shape that you write, with an example of how the branch of a card will be called.
- **The usage screen:** what the agents of a project consumed, by day, card, stage, and model, or of all projects together, in cost or in tokens. The cost is an estimate at API prices, and the screen says what is missing from it: a CLI that did not tell its tokens, or a model without a known price. Runs of before are there too, and so are the ones that you stopped.
- **The limits of your plans**, as Claude Code and Codex themselves tell, with a mark of where the use should be by now and a warning when it ends too early. The app reads no credential. The button of the top bar gets a dot when a week is ending.
- **What you did outside Code Studio** counts too, if you allow it: only the date, the folder, the model, and the tokens of the sessions of Claude Code and Codex. "Erase and stop" in the settings removes everything that was read.
- **Routines run by themselves** while the app is open, at their time. Schedules follow the five fields of cron in the time of your computer; before, any of them meant every minute. The screen says each schedule in words and shows the next times. A routine that you created before this waits until you let it run, and one that is still working does not start twice.
- **The terminal of the computer opens above the status bar**, on any screen, with a button or Ctrl+`. It begins in the folder where you are: the project, the worktree of the card, or the copy of the conversation. Have as many as you want, two side by side, or one that fills the window. Each is called by what works in it, keeps what it wrote while you look at something else, and asks before it stops a program. Addresses open with Cmd or Ctrl and a click.
- **A panel at the right with tabs** in cards and conversations: details and changes are always there, and you add files, subagents, or notes. It changes size and hides.
- **Leaving with agents at work:** the app asks before it closes, with the list of who works. Wait for them, and it closes by itself when they end, or stop them and leave.
- **A separate copy for a conversation:** when another agent already works in the folder of the project, a new conversation can have a branch and a folder of its own, from the last commit. In the end its changes go to the project without a commit, or are discarded.
- **When a plan runs out** you go on with another CLI, or ask to be told when the plan is back. The app never switches by itself.
- **A new icon.**
- **Notices from every project**, not only from the open one, with the name of the project. A click goes there.
- **A failed automation asks for you**, in the attention list and in the notices, until it works again. The switch in the settings works now.
- **Search in the public MCP registry**, in a new tab when a server is added. Before anything runs, the app shows the exact command and version, who published it, its code, and what it asks for. The keys go to the vault. It also says when this computer lacks the program that runs it.
- **The `cs` command in the terminal:** Settings installs it with one click and no password, says when the terminal does not find it and which line solves it, and never replaces another program. With another name, the hooks of your projects follow it.
- **Gemini and OpenCode wait for you too:** a permission in the middle of their work shows in the card or in the conversation, as in Claude Code and Codex. In OpenCode a refusal stops the action and not the whole work.
- **Commands show what they print while they run**, once a second, in Codex and OpenCode.
- **Notices of the system:** when an agent or a card begins to need you and the app is not in front of you, the computer tells you, and a click opens it. Settings already had the switches; now they work, except the one of automations.
- **Skills reach the agent:** the skills picked in an agent profile go with its instructions, the ones of the project before the ones of the computer. A run with a skill that was deleted, or with too much text, does not start and says why.
- **Guided review for any stack:** it runs the tests and linters of Rust, Node, Python, Go, Java, and .NET projects, found from the files of the project, and the verification gates of the review stage. A level without a known command says so.
- **Sprint of a card:** pick it in the details of the card.
- **Conversations show the work:** a free conversation now follows the agent as a card does, with its actions, diffs, plan, usage, and model, and Claude Code and Codex wait there for your permissions and answers. Earlier answers keep their work in one line that opens. Each message picks the CLI and what the agent may do: only read, ask first, or change the project.
- A conversation begins with its first message, which also names it, on the CLI chosen in the settings. The list shows them by day, and which ones wait for you, work, or failed. One that waits is in the attention list too.
- **Answer the agent while it works:** when Claude Code or Codex needs a permission or a decision in the middle of a card run, it waits for you. The card shows the whole command or the lines it wants to change, and you allow it once, allow it for this run, or refuse. Questions take a choice, many, or your own words, or you let the agent decide. The board, the header, and the attention list say which card is waiting, and that time does not count toward the limit of the run. Cursor and Kiro do not wait, and the card says so.
- **Follow the agent while it works:** the card shows what the agent says, reads, runs, and changes, each with its state, instead of raw lines. Files open as a diff, commands show their output, and the agent's own plan, usage, and model stay beside them. It works for Claude Code, Codex, Cursor, Gemini, and OpenCode; Kiro and other CLIs only write text, so their paragraphs are shown. A line in an unknown format is kept as it came.
- **Runs can be read again:** the last 30 runs of each card stay in the database with everything they did, also the ones that failed or were stopped.
- **Usage that says what it knows:** input, cache, output, and reasoning tokens and the cost, marked as complete, partial, or unavailable. A number the CLI does not report is never shown as zero, in the journal either.
- Reaching the usage limit of a plan is told apart from a failure, with the time it is available again. An action refused by the permissions shows as refused.
- **Refinement by questions:** one question at a time, with numbered answers, the one the agent suggests first, or an answer in your own words. It works with the keyboard alone (1 to 9, 0, and Enter). Every answer can be checked and changed before the agent writes the spec.
- **Agents by stage:** Settings picks the agent of each of the nine stages, for one project or for every project, and optionally another CLI for it. Card runs, refinement, and auto-fix use that agent; a run can use another one just once. Without a pick, a profile made for the stage works on it. Picks live in `stage-agents.json`, in the configuration folder or in the project's `.orch-v3`.
- **MCP servers screen:** 26 recommended servers, a manual form with arguments, variables, and headers, and a JSON block pasted from a README. Each server shows its status, keys, sign-in, and tools, and can be tested, edited, turned off, or removed.
- **Sign-in to remote MCP servers:** Orch signs in through the browser (OAuth 2.1 with PKCE), renews the access by itself, and keeps tokens in the vault. Services that only accept registered apps ask for the client id and secret. The browser comes back to `127.0.0.1:47318`; `ORCH_OAUTH_PORT` changes the port.
- **Tool permissions:** tools that read are allowed and tools that write stay off until a person allows them, one by one. The choice reaches Claude Code, Codex, Gemini, OpenCode, and Kiro; Cursor cannot refuse single tools, so it only gets servers with every tool allowed.
- **MCP servers reach the agent:** card runs, auto-fix, and free sessions connect to the servers chosen in the agent profile, or to every enabled one when none is chosen, with secrets read from the vault. Until now the servers were only listed and tested.

### Changed

- **The buttons of the panels have icons of their own.** The one of the side bar shows how wide it is, and the one of the terminal is a prompt. The usage button says its name, and which plan is ending its week.
- **The project is the context of the navigation.** Without a project, the side bar and the commands only have what works without one: Overview, Projects, Agents, MCP, Automations, and Doctor, with the settings at the end. The others come with the first project and go away with the last one, and a page about a project goes to the overview.
- **Only the agents that you have show in the health of a project.** One that is not installed is not a warning anymore: only having none is a problem. The Doctor screen is called Health, and shows the same.
- The icon in the card of a project has the color of the worst that was found: green when all is well, amber when something could be better, red when something is broken or missing. The number counts all that there is to solve.
- **Cards have no type anymore.** Feature, bug, hotfix, and chore followed different ways, and now all follow the same one. The cards that exist go to the stage that does the same work, and their type becomes a label the next time that their board is saved. The types of issues give a label now, and have to be chosen again in the settings of the project.
- The nine stages became six: the analysis and the test design are part of the plan, the prompts are part of the tasks, and the verdict is part of the review. Profiles, hooks, automations, and what was recorded follow the new names by themselves.
- A new card begins without a `spec.md`: the agent writes it. A postmortem can be written for any card, and none has to.
- The name of a branch has no `{type}`. A project that used it gets the name without it.
- The buttons that show the names of the menu and the terminal are at the top right, and the version is at the end of the status bar.
- The screen that opens the app has the same name as the top bar, with the painted Studio.
- **The usage screen begins with the total**, who made it, and when. Cost, tokens, and limits are views of their own, the cost is also split by what the tokens were for, each kind with a color of its own and an explanation under the pointer, the chart has a line for each agent, a menu with the logo, the cost, and the last use of each agent keeps the whole screen to the ones that you pick, and one table shows the details by model, card, stage, project, or day, 20 rows at a time.
- Cursor CLI is called Grok Build, its new name.
- The name of the app has its own look: rounded letters for Code and brush strokes for Studio.
- The menu at the side has no box to switch projects anymore, because the top bar does it. Making the menu narrow and customizing it look like the other items.
- The app accepts the certificates that your system trusts, as the ones of a company, when it talks to other servers.
- **The settings have no save button:** each change takes effect at once, and going back to the general setting can be undone. Verifications moved from the Quality screen to the settings of the project; Quality keeps the results.
- A verification or a hook of a project needs the project to be prepared, because it is kept in `.code`.
- **The Terminal screen is gone.** The terminal moved to the panel at the bottom, beside the output, runs, and checks of a card. The journal has a screen of its own. Agents begin in conversations only. Opening a terminal is not written in the journal anymore.
- **The database works less and stays small:** connections stay open, a run that happens only writes what changed instead of all of it every three seconds, and free space goes back to the disk. The journal keeps a year, and the history of automations and stage hooks 90 days.
- **A copy before each upgrade of the database** stays in `backups/`, in the configuration folder, the last two of them. Without room for it the upgrade does not begin, and the app says so.
- **Everything in the language of the person:** journal entries, automation results, the findings of the spec analysis, rollout checks, blockers of the pull request, the profiles that come with the app, and `cs --help` with its refusals. The backend wrote these in English. Portuguese and Spanish also got the 60 texts of the settings, skills, quality, and agent profiles that were still in English.
- The pull request of a card is named after the card, not "Code Studio assisted exit", and the screen says each thing that blocks it.
- An automation without its project, card, gate, command, or sprint says which one is missing.

### Removed

- The RAG screen, its settings of patterns and sizes, `cs rag`, and the tools `rag_search` and `rag_status` of the MCP server. The memory of the project does the same without anything to set up or to index. A client that called `rag_search` calls `knowledge_search`.
- The title, the tags, and the source of a memory. The ones that already exist keep their title as the first line of the text.
- Push subscriptions, which nothing used, and the routes that read a single sprint, ADR, rule, or memory.

### Fixed

- A skill whose file has no header is read, with the name of its folder, and one that cannot be read no longer hides the others.
- A project with an error in its `project.toml` no longer hides every project of the page.
- A folder with a repository that has no commits yet is not told that its base branch is gone.
- **The constitution of the project reaches the agents of the cards.** It was looked for in the folder of the card, where it never is.
- A review that asks for changes is done again after them, instead of going on with the old findings.
- A clone goes to a folder of its own inside of the one that you choose. Before, choosing a folder that exists always failed.
- On macOS the name of the app no longer sits under the buttons of the window. In full screen, where they hide, the name goes back to the edge.
- A conversation no longer shows as stopped for a moment when its agent ends.
- Gemini CLI and OpenCode are found on the computer. They answer their version without a name, and the app took them for other programs.
- **The agents of a card work in the folder and the branch of the card.** From Build on, each card has its own, so two cards no longer mix their changes in the branch that the project has open. Before this the app made the folder and the agents did not use it.
- A branch that already existed keeps its commits when the app makes the folder of its card, also when somebody deleted the folder. Before this the branch began again from the base.
- The review of a card shows everything that changed since its base, committed or not, and runs its tests in the right folder.
- Leaving a terminal could break the whole screen, accented letters could arrive broken, and what was typed fast could arrive out of order.
- A terminal that ended still showed as running.
- "Run again" in the journal is only for commands. On an agent run or a check it typed the title into a terminal.
- When the app cannot start its own backend, a message says so. It used to close in silence.
- Approving a gate, giving a verdict, and delivering run the stage hooks and the automations, like the advance button. A hook that fails keeps the card where it was.
- A card whose last run failed still asks for you after the app opens again, and a failure that a later run solved leaves the attention list.
- The card page no longer asks forever for a worktree plan that was refused: it shows why, with a button to try again.
- Skills written for other tools, without quotes in their header, are read. One of them used to hide all the others.
- **Closing the app no longer loses a run:** what the agent did until then stays in the card or in the conversation, marked as interrupted. Before this the whole run disappeared.
- Codex changes show their lines, a warning of Codex is no longer shown as an error, and its other tools appear by name.
- An action refused by Claude Code or Gemini shows as refused instead of failed, and a plan the CLI did not accept is not shown. In OpenCode, a command that ends with an error shows as failed.
- Output that is not UTF-8 no longer hides everything the agent writes after it.
- When an agent ends with an error, the screen shows its last words instead of the exit code alone.

- **A run ends only after its results are saved:** the spec, questions, and journal entry are in place before the screen hears that the run finished. Before this it could read the card too early and show the old spec.
- The app, the command line, and agents can record at the same moment: writes wait for each other, and ids no longer repeat between processes, which made one record replace another.
- A database written by a newer version of the app is refused instead of changed.
- Card artifacts, sprints, and the RAG settings are replaced in one step, so an interrupted write no longer leaves a cut file.
- **Board changes no longer overwrite each other:** the app, the CLI, and finishing agents take turns on a lock and replace `board.json` in one step. Before this, two changes at the same moment kept only the last one, and an interrupted write could leave the file cut.
- Two quick clicks start one agent, a run that does not start leaves the card as it was, and cards created in the same millisecond all stay.
- A project without rules files no longer breaks the completion checks; it only gets a warning.
- The card page reads everything again when a run ends, and the board follows runs while an agent works.
- A damaged card in `board.json` stops the change instead of being dropped on the next save.

### Changed

- API: a run has one address for cards and conversations, `/api/projects/{id}/runs/{run_id}/{stream,output,items/{item_id}/answer}`, instead of one under its card. Sending a message answers when the agent begins, not when it ends, and `409 session.busy` while it works.
- The side chat became notes for you: it answered every message with the same text, and no agent read it.
- Going back to a point is refused while the agent works, and a point without a name no longer gets one in English.
- Settings that nothing read left the app and the API: quiet time, stop time, and input mode of a conversation, with its health.
- The card no longer shows the tools of a conversation that only had the same title.
- **New look:** navy and violet, dark and light, with the card as a workbench: stages at the top, contents of the run at the left, documents, run, and files as tabs, details at the right, and output, runs, and checks in a panel below. The side menu starts narrow, and notifications moved to the top bar.
- An agent may work for one hour instead of ten minutes before it is stopped.
- API: `GET …/runs/history` and `GET …/runs/{run_id}/output` are new. The stream of a run starts with everything until then (`output`) and sends each action as an `item`; `tool_use` and `metrics_updated` are gone, and a run no longer carries token counts of zero.
- **Orch Studio is now Code Studio.** The command is `cs` instead of `orch`, the folder of a project is `.code` instead of `.orch-v3`, environment variables start with `CODE_STUDIO_`, and the app id is `studio.code.desktop`. Entries below keep the names of their time.
- The first start carries everything over. The configuration folder is copied and the previous one stays as it was. In each registered project `.orch-v3` becomes `.code`, together with what points to it: board, specs, `.gitignore`, `AGENTS.md`, installed hooks, rule files, and Git worktrees. The rename shows up as a change to commit. Secrets of the system keychain move when they are read, and the RAG index has to be built again.
- Agents answer in `code-artifact` and `code-questions` blocks, and new card branches start with `code/`.
- Crates lost their prefix: `domain`, `application`, `infrastructure`, `contracts`, and `bootstrap`. Only the two that run keep one, `code-cli` and `code-server`. None of them can be published by accident.
- **No fixed text in failures.** Every refusal of the backend is a code with a message in English, Portuguese, and Spanish; the server answers `{ "code", "subject" }` and never a sentence. Ten screens that showed raw server messages now speak the language of the app. Technical details go to the log.
- The command line speaks the language chosen in the app, with the same messages. JSON and `key=value` output did not change.
- Asking for something that does not exist answers 404 instead of 400.
- A project folder that does not exist says so, instead of reporting a file failure.
- Screen tests unmount what they render, which stops the desktop suite from failing now and then.
- A failed agent run says why (time limit, exit code) in the language of the app: the `failed` event carries `code` and `subject` instead of `message`.
- **One API surface.** Every path starts with `/api`; `/api/v3` is gone. Everything of a card lives under `/api/projects/{id}/cards/{card_id}`, folders that are not registered yet under `/api/workspaces`, the summary of projects at `/api/hub`, and conversations under `/api/agent-sessions`. The second terminal API (`/api/terminal/sessions`) was removed.
- Production code no longer has switches for tests: the `ORCH_REVIEW_CHECKS_STUB`, `ORCH_VERIFICATION_STUB`, and `ORCH_STAGE_HOOK_STUB` variables, which made checks pass without running, are gone. Tests put stand-ins behind the ports.
- CI fails when `bindings.ts` does not match the Rust contracts. Unused OpenAPI annotations and the old names of generated types were removed.
- What was left for later is in `BACKLOG.md`.
- **Fewer, clearer layers.** A use case is one file instead of a folder of four; the composition root is split by context; automation actions, which run use cases, moved from the infrastructure to the application layer. In the desktop app, hooks take their ports from `application/gateways` and no longer show text: screens do. Lint rules keep it this way.
- Failures of agent profiles, vault, and approvals say what went wrong when the server gives a reason, and keep their general message otherwise.
- Removed three use cases that nothing called.
- **One storage model.** What a team shares stays in files of the project's `.orch-v3` (board, specs, approvals, questions, knowledge, sprints, picked agents, MCP servers). Settings that people edit stay in files of the configuration folder. Everything the app records by itself lives in one database, `orch.db`, in that folder: registered projects, conversations, metrics, journal, worktrees, hooks, verification, automations, labels, agent profiles, devices, and vault metadata. The search index, the RAG index, and the probe cache can be deleted at any time.
- Conversations, metrics, and worktree records no longer go into the project's repository, and nothing is written to `~/.orch-v3` anymore: devices, push subscriptions, acknowledged attention items, global MCP servers, and the search index follow the configuration folder.
- The first start imports the earlier databases and files, once, and leaves them as they were. A project on a disk that is not connected is imported when it comes back.
- The default agents for plan, implement, and review are gone, along with `--global-agent-kind`: they were stored and no run used them. Starting a run no longer needs a provider.
- **One lifecycle per card:** a card stores only its stage (`specify`, `analysis`, `test_design`, `tasks`, `prompts`, `implement`, `review`, `verdict`, `release`, `done`). The board column, the progress bar, the pending decision, and the next step are computed from it in one place, so every screen says the same. Status, phase, journey step, and profile stage no longer exist as separate values.
- `board.json` holds `stage` instead of `status` and `phase`. There is no conversion: a card without a valid `stage` is reported as unreadable and never overwritten. Journal entries, hooks, verification gates, and automations stored under the old stage name are updated when they are imported.
- Homologation and production are steps of the release, told apart by the rollout. Only the rollout approves its two gates, and closing the release is the only way to deliver a card; it checks open questions, pending approvals, and uncommitted changes first.
- Approving a gate leads to the next stage of the card's track, never backwards, and going back to a stage asks for its approvals again. Stages that the track skips are skipped in both directions.
- The planner asks for the test design and for the implementation instead of assuming they were done, and a hotfix is implemented before its review.
- The attention list shows the decision a card is waiting for instead of every gate not approved yet.
- API: `stage`, `active_stages`, and `stages` replace `phase`, `active_phases`, and `journey_steps`; the transition takes `{ "stage" }`; the automation event is `card_stage_changed`.
- Removed `POST …/move`, `POST …/runs/unstick`, and `orch board move`: nothing is left for them to repair or move.

- A run that cannot start says why, in the user's language. The CLIs also get the full search `PATH`, so agents and `npx` servers work when the app is opened from the desktop.

- Card runs use the model, reasoning effort, and system instructions of the stage's agent profile. Model catalogs offer aliases and the provider's default instead of dated ids; a model that left the catalog falls back to the provider's default.
- Agent sessions send the earlier messages with each turn and always run the CLI in its non-interactive mode.
- OpenCode runs work: the command line was keyed to a slug the provider does not use.

- `orch serve` prints a JSON line with `api_base_url` and `api_token` when it is started by hand. `--device-auth` is gone: paired devices are always accepted and a credential is always required.
- Browser mode goes through the Vite proxy (`ORCH_API_TOKEN`, `ORCH_API_BASE_URL`), which replaces `VITE_ORCH_API_URL`.
- Access refusals carry only a code; the startup screen shows failures in `en`, `pt-BR`, and `es`, and the HTTP client keeps the server's code for every method.

### Added

- **PR-08 — Automations, consolidated settings & global command palette:** Automations bounded context (event triggers, `@every`/cron scheduled routines, run history, board hooks on card move and journey transition) with SQLite `automations.db`, HTTP `/api/v3/automations/...`, attention/shortcut preferences and sanitized `GET /api/v3/support-bundle`; desktop `/automations` screen, Settings four-group sidebar with `/` quick search plus Attention, Shortcuts, and Observability sections; global `⌘K`/`⌘P` command palette (cmdk + virtualized search); regenerated `bindings.ts`, i18n (`en`, `pt-BR`, `es`), Playwright `pr-08-automations-settings-palette` E2E.

- **PR-07 — Provider usage, journal telemetry & vault redaction:** `SecretRedactor` with settings-backed `redact_vault_secrets` (default on) applied on journal persistence; optional journal metadata (`agent_profile_id`, journey `stage`, token/cost/duration micros); `GetProviderUsageOverview`, `GetJournalTelemetrySummary`, and usage privacy settings APIs (`/api/v3/usage/...`, extended journal list filters); desktop Overview **Spend & Usage** chart (`7d | 14d | 30d`), TopBar usage popover, Journal telemetry filters/summary and privacy toggle, Settings **Usage & Quotas**, regenerated `bindings.ts`, i18n (`en`, `pt-BR`, `es`), and Playwright `pr-07-provider-usage` E2E.

- **PR-06 — Verification gates & stage hooks:** Bounded verification gate loops per journey stage (CRUD on **Quality**, run from Card Journey with attempt timeline and outcome badges), global/project stage hooks under **Settings** (pre/post timing, fail-closed), HTTP `/api/v3/.../verification-gates` and `/api/v3/stage-hooks`; desktop `verification` and `stageHooks` gateways, React Query hooks, regenerated `bindings.ts`, i18n (`en`, `pt-BR`, `es`), and Playwright `pr-06-verification-gates` E2E with `ORCH_VERIFICATION_STUB` / `ORCH_STAGE_HOOK_STUB`.

- **PR-05 — Multi-root workspaces, 3-layer base branch policy, lazy worktrees & assisted exit:** Domain `GitBranchName`, `CardWorktreeSpec`, drift/rebase/assisted-exit types, `AdditionalRoot` / `WorkspaceOverlay`; application use cases (lazy spec on card create, materialize on Implementation, drift sync, `rebase --onto` preview/apply, assisted PR targeting card `base_branch`); HTTP `/api/v3/projects/{id}/cards/{card_id}/worktree-*` and `/workspace/additional-roots`; desktop Card Journey git header (`GitBranchPicker`, lazy/materialized pill), `worktree` gateway + hooks, i18n (`en`, `pt-BR`, `es`); `[git] branch_naming` in `project.toml`.

- **PR-04 — Board Kanban v2 fidelity (5 columns + Needs you) & 9-step card journey:** Domain `BoardColumn` / `CardJourneyStep` projection rules (approvals, `[NEEDS CLARIFICATION]`, agent runs), SQLite label taxonomy (`label_groups.db`), HTTP `/api/v3/projects/{id}/board/projection`, card journey + transition routes, `/api/v3/label-groups`; desktop toolbar (Status|Type, Mine|All, search, label filter), 9-segment `StepBar`, Card Journey 9-step stepper + workbench integration, Settings **Delivery → Labels & Taxonomy**; `chore` card type; regenerated `bindings.ts` and extended E2E/Vitest coverage.

- **PR-03 — Spec-kit pipeline, durable sessions v2, and side chats:** Vertical-slice SDD bounded context with `/api/v3/projects/{id}/cards/{card_id}/specs` (list/read/write artifacts, `tasks.md` checkbox toggle, constitution analyze gate); durable session SQLite store (`checkpoints`, `/side` messages, watchdog behavior) with checkpoint create/preview-rewind/rewind and git tree capture; HTTP `/api/v3/sessions/{session_id}/...`; desktop Card Workbench tabs (**Spec | Plan | Tasks | Diff | Agent**), Sessions side chat (`⌘⌥S`), health indicator, rewind dialog, and Settings **Delivery → General** copy; regenerated `bindings.ts`, mapper contract tests, and Rust/HTTP/Vitest coverage.

### Fixed

- Projects hub listing: no per-project global doctor probes, reused git/config snapshots for rollups, bounded parallel inspection (8-wide).
- Hub UI: terminal icon navigates to `/terminal`, doctor dialog lazy-fetches with re-run, responsive card grid, enriched list rows, shadcn tooltips, register/remove hub cache invalidation.
- Project init: `project.toml` base branch follows detected git default; legacy `project.json` validated when present.

### Added

- `PUT /api/v3/projects/{id}/git-policy`, Settings → Git & worktrees with virtualized `GitBranchPicker`, analyze API branch catalog for add-project flow.

### Added

- **PR-00 — Electron desktop shell + Rust sidecar foundation:** Replaced Tauri v2 with a hardened Electron shell (`contextIsolation`, `sandbox`, typed preload `orchDesktop` bridge) that supervises `orch serve` on loopback with ephemeral ports and `/api/health` readiness; Calm Monochrome Modern IDE design tokens (dark default + light parity), `38px` title bar / `216px` sidebar / `24px` status bar chrome, bundled Inter + JetBrains Mono variable fonts, `sonner` toasts, and `@xterm/addon-webgl` / `@xterm/addon-search` on the terminal surface with WebGL disabled for headless E2E; HTTP-only renderer gateways; `electron-builder` release matrix (macOS, Linux, Windows) bundling the `orch` sidecar.
- **PR-01 — Projects Hub (Cards | List), git policy layer 1, and project doctor:** `GET /api/v3/projects/hub` returns git inspection, `.orch-v3/project.toml` + `constitution.md` initialization, read-only `github/spec-kit` detection, doctor rollup, and operational counters; `GitWorkspaceInspector` / `OrchProjectConfigReader` adapters; extended project doctor checks (base branch, constitution, MCP JSON) with `POST /api/v3/projects/{id}/doctor`; virtualized Calm Monochrome Projects Hub UI (toolbar filters, hub cards, doctor dialog, **Open** activates project context and updates the title bar breadcrumb).
- **PR-01B — Agent profiles & provider model catalog:** `AgentProfile` aggregate (global SQLite at `~/.orch-v3/agent_profiles.db`, six built-in seeds, custom CRUD), per-project overrides in `.orch-v3/agents/<slug>.toml`, live provider model catalog filtered by installed CLIs, HTTP `/api/v3/agent-profiles`, `/api/v3/projects/{id}/agent-profiles`, override routes, and `/api/v3/providers/models`; desktop `/agents` scope switcher with `OrchEntityPicker` editors, Settings **Providers & models**, and terminal toolbar `OrchAgentProfileSelector` beside `OrchActiveCliSelector`.
- **PR-02 — Two-layer permissions, interactive approvals, and native OS vault:** Domain permission evaluator aligned with `PermissionCeiling`, interactive approval gates, and `vault:<scope>/<key>` metadata; SQLite approval and vault metadata stores under `config_dir`; OS keychain secret storage with ChaCha20-Poly1305 encrypted file fallback (`ORCH_VAULT_FORCE_FALLBACK=1`); HTTP `/api/v3/approvals`, `/api/v3/vault/secrets`, `/api/v3/vault/status`, and SSE `/api/v3/events/approvals`; hub `vault_secret_count` from vault metadata; desktop `/vault`, Settings **Permissions & vault**, pending-approval drawer/banner with session grants, and i18n parity (`en`, `pt-BR`, `es`).

### Added (prior milestones)

- **Obsidian & Porcelain design system:** Semantic Tailwind v4 tokens (Obsidian dark / Porcelain light), docked flush shell chrome (`48px` top bar, status bar, nav rail), and `OrchBrandWordmark` (ORCH + brush **Studio** in Iris).
- **Module 01 — Terminal & Journal:** Multi-session PTY registry with metadata (`cli_provider`, scope, project/card links), `kill`+`wait` on stop, SQLite journal at `~/.orch-v3/journal.db`, HTTP (`/api/terminals`, `/api/journal/entries`) and Tauri IPC parity, desktop workspace (tab strip, 1↔2 split panes, ⌘T palette, 3-zone journal + inspector), `OrchActiveCliSelector` / `OrchEntityPicker`, and Playwright `terminal-journal` E2E coverage.
- **Project files, agent sessions, and attention queue (PR 7):** Worktree file browser on **Changes → Files** (tree, search, breadcrumb, monospace preview), `/sessions` free-form agent chat (list, provider select, composer, stop), project-scoped attention queue API in the desktop shell (popover with filter, dismiss, deep-link navigation), and Vitest/Playwright coverage.
- **Rollout — Homologation → Production (PR 6):** Domain rollout aggregate (`CardRolloutRecord`, validation checklist, deployment statuses), `CardRolloutStore` with filesystem adapter (`rollout.json`, `release.md`, hotfix `postmortem.md`), five application use cases (get/record deployment/validation, promote, complete release), extended reconciliation planner activities for homolog → production → done, REST + Tauri IPC, Card Journey **Rollout** panel (Homologação & Produção), and Rust/HTTP/Vitest/Playwright coverage.
- **Guided review, tests, and Gate 4 verdict (PR 5):** Review domain model (`ReviewFinding`, `TestLevelResult`, traceability, layered diffs, `CardReviewReport`, auto-fix loop); `TEST_RUN` / `CODE_SCAN` / auto-fix activities in `CardReconciliationPlanner` with Gate 4 enforcement; report store, check runners, git diff adapters, and use cases (`GetCardReviewReport`, `RunCardReviewChecks`, `TriggerCardAutoFix`, `SubmitCardVerdict`); HTTP/Tauri APIs; Card Journey **Review** tab with overview, diffs, findings, tests, traceability, and verdict panel; Rust/Vitest/Playwright coverage.
- **Action-oriented Kanban v2, planner, and card journey (PR 4):** Five-column board (`with_agent` WIP limit, `with_you`, `waiting`, `staging`, `done`) with type filters and `KanbanCard` accents; pure `CardReconciliationPlanner` and live `AgentRun` domain model; artifact store, direct CLI agent runner (no shell `-c`), registry-synced runs, validated run snapshot/stream use cases, Tauri live-run event IPC; Card Journey artifact editors, Gate 1–3 approvals, and Live Execution panel; Rust/Vitest/Playwright coverage including Kanban v2 E2E.
- **Collapsible customizable sidebar (PR 3):** Delivery / Engineering / Workspace groups, expanded ↔ compact rail, hide/show secondary items with **More (N)**, active-project chip with one-click switch to `/projects`, and persisted `uiStore` layout state.
- **Inline Project | Global scope** on Skills, Quality, and Terminal: global skills under `~/.orch-v3/skills`, workspace-wide quality aggregates, and optional working-directory terminal sessions without an active project.
- Vitest coverage for sidebar rail/hidden items and scope switcher; Playwright journeys for sidebar customization and global scope.

### Fixed

- Board reload after moving a card to **Done** no longer returns HTTP 500; persisted cards rehydrate without enforcing live transition rules.
- **Needs you** no longer triggers board fetches for a removed or invalid active project.
- Project **initialize** is idempotent when the workspace path is already registered (returns HTTP 200 after ensuring `.orch-v3` / `AGENTS.md` files exist).

### Added

- Kanban **Staging** (`staging` / Homologação / Homologación) column between **In progress** and **Done**, with domain transitions, API/persistence support, and UI styling.
- Sidebar **Active project** vs **Global** sections (superseded in PR 3 by Delivery / Engineering / Workspace groups and the active-project chip).
- `/changes` route for the Git changes view (legacy `/git` redirects).
- **Scalable projects catalog (PR 2):** extended `Project` registry metadata (`favorite`, `last_opened_at`, `stack_tags`, kind, lightweight health), `GitHubRepoRef` validation, `POST /api/v3/projects/clone`, activate/favorite APIs, windowed `/projects` UI (cards/list/compact), and Clone from GitHub dialog with full i18n and tests.

### Changed

- Splash boot copy respects the language cached in local storage before settings hydration.

### Orchestration domain foundation (PR 1)

- **Domain:** `CardType`, `CardSize`, ten-phase `CardPhase`, six `HumanGate` values, `FlowTrack` / `TrackDefinition` for all nine type×size combinations, and extended `Card` aggregate (`phase`, `spec_dir`, sprint link, phase advancement).
- **Specs:** `CardSpecScaffolder` port with `FileCardSpecScaffolder` writing English `spec.md` under `.orch-v3/specs/<card_id>/`; board persistence stores orchestration fields with backward-compatible defaults.
- **API & UI:** Board create/list responses include orchestration metadata; desktop board UI adds type/size selectors and a ten-step `StepBar` progress indicator with full i18n parity.
- **Tests:** Domain flow-matrix coverage, infrastructure spec scaffolding, HTTP board integration tests, Vitest mapper/step-bar tests, and Playwright typed-card journey.

## [3.0.0] — Waves 1–9 (stable)

Orch Studio **3.0.0** completes the v3 clean-slate program: hexagonal Rust backend, Tauri v2 + React 19 desktop, CLI and HTTP adapters, and vertical-slice frontends with full `en` / `pt-BR` / `es` i18n parity.

### Wave 9 — Final release

- **Desktop auto-updater:** `tauri-plugin-updater` + Settings **Updates** section (version, status, check, download progress, install & restart) with graceful browser/dev behavior.
- **Playwright E2E:** `apps/desktop/e2e/` exercises real `orch-server` + Vite preview journeys (workspace, board persistence, command palette FTS search, settings/devices/updates, skills, quality, language switching); CI `e2e` job on Linux.
- **Release polish:** version **3.0.0** across workspace and desktop manifests; `release.yml` generates signed updater artifacts when `TAURI_SIGNING_PRIVATE_KEY` is set; README and this changelog updated.

### Wave 8 — Devices, notifications & workspace index

- Device pairing, bearer auth, push subscription storage, attention feed, and SQLite FTS5 workspace search (command palette integration).

### Wave 7 — Settings, skills & quality

- Global/project settings, skills catalog, session quality metrics, and related transports (REST, IPC, CLI).

### Wave 6 — Flow orchestration

- Gates, approvals, agent questions, per-card git worktrees, and Tier 3 native CLI hooks.

### Wave 5 — Agents & desktop UX

- Telemetry parsers, agent rule sync, command palette, multi-OS release matrix, and provider styling.

### Waves 1–4

- Doctor, analyze/init, knowledge/RAG, MCP registry, git/board/terminal, and Phase 0 health/agents/projects.

## [3.0.0-alpha.0] — Wave 7 (historical)

See git history for milestone-level alpha notes prior to the 3.0.0 stable release.