# Code Studio — Architecture

Clean-slate **DDD + Hexagonal (Ports & Adapters)** workspace. See [AGENTS.md](./AGENTS.md) for standing rules.

## Layer diagram

```mermaid
flowchart TB
  subgraph edge [Driving adapters]
    UI[presentation/ React]
    CLI[code-cli]
    HTTP[code-server]
    ELECTRON[Electron shell + cs sidecar HTTP]
  end

  subgraph contracts [contracts]
    DTO[serde / specta DTOs]
  end

  subgraph app [application]
    UC[Use case handlers per slice]
    Out[Outbound ports]
  end

  subgraph domain [domain]
    BC[project / board / agent contexts]
  end

  subgraph infra [infrastructure]
    Adapters[Per-adapter files]
  end

  subgraph root [bootstrap]
    DI[Composition root]
  end

  UI --> app
  CLI --> UC
  HTTP --> UC
  ELECTRON --> UC
  edge --> DTO
  DTO --> UC
  UC --> Out
  UC --> domain
  Out --> Adapters
  Adapters --> domain
  DI --> Adapters
  DI --> Out
```

## Crate layout (vertical slices)

```
domain/<context>/            value objects, aggregates, rules, errors
application/<context>/
  ports/<port>.rs                 what the context needs from outside
  use_cases/<use_case>.rs         query, handler, and output of one use case
  use_cases/<use_case>_test.rs    its tests, when they do not fit inline
infrastructure/<context>/    adapters; `schema.sql` when the context has tables
  shared/database/                the one database of the machine
contracts/<context>/         transport DTOs and their mappers
bootstrap/runtime/
  mod.rs                          Runtime and the order of the wiring
  foundation.rs                   configuration folder, database, clock
  <context>.rs                    ports of a context, their adapters, and access to them
  test_doubles.rs                 stand-ins for the adapters that start programs
code-server/routes/<context>.rs   HTTP
code-cli/commands/<context>*.rs   command line
apps/desktop/electron/            main process starts `cs serve`; preload exposes native bridges
```

## HTTP API

One prefix, `/api`, and one place for each thing. Paths have no version: the app and its server ship together.

| Path | What it is |
| --- | --- |
| `/api/projects/{id}/…` | Everything of a registered project |
| `/api/projects/{id}/cards/{card_id}/…` | Everything of a card: journey, runs, review, rollout, specs, worktree, verification |
| `/api/projects/{id}/knowledge/…` | Memories, decisions, rules, the chosen documents, and `search` in all of them. `/api/memory-choices` says whether agents are reminded |
| `/api/projects/{id}/board` | The board as a whole and its columns |
| `/api/workspaces/{analyze,init,clone}` | Folders that are not registered yet |
| `/api/project-workspaces` | Workspaces that group registered projects |
| `/api/initiatives` | Cross-project initiatives: contract, waves, changeset, stop, cancel |
| `/api/hub` | Summary of every project |
| `/api/projects/{id}/runs/{run_id}/…` | One run of an agent, for a card or a conversation: its stream, its output, and the answers to it |
| `/api/projects/{id}/agent-sessions/…` | Conversations, their runs, the messages that wait in `…/queue`, and the pictures of the messages in `…/images/{id}`. `…/hand-off` and `…/continue` go on in another one |
| `/api/agent-sessions/{id}/…` | Checkpoints, notes, and the separate copy of a conversation |
| `/api/terminals/…` | Terminals of the computer, without an agent |
| `/api/registry` | Machine catalog of git registries (Organization, User, Workspace) |
| `/api/projects/{id}/registry/…` | Effective registry of a project: overview, sync preview and apply, pin, override, trust, materialize |
| `/api/<context>/…` | What does not belong to a project: agents, vault, automations, devices, usage… |

The desktop app calls the same API on the sidecar that Electron starts. `bindings.ts` comes from the Rust DTOs, and CI fails when it is out of date.

## API access

Every request passes `AuthorizeApiRequestHandler` before it reaches a route, on loopback too:

| Check | Rule | Refusal |
| --- | --- | --- |
| Host | On a loopback bind, `Host` must name this machine (blocks DNS rebinding) | `403 api_access.untrusted_host` |
| Origin | Browser pages must be in `--allow-origin`; a cross-origin request without `Origin` is refused | `403 api_access.untrusted_origin` |
| Credential | Session token or a paired device token; only `GET /api/health` and `POST /api/devices/pair/complete` go without | `401 api_access.missing_credential` / `api_access.invalid_credential` |

`domain::api_access` holds the rules, `application::api_access` the use case, and `code-server/src/api_access.rs` only translates HTTP. Refusals carry a code and no text; the UI looks up `errors.<code>` in the catalogs of `locales/errors`, as it does for every other failure.

What happened is kept the same way. The journal and the results of automations hold an `ActivityText` (`domain::journal`): words of a person or of a program stay as they are, and a message of the app is a code with its values, which `activityTextLabel` says in the language of the person. In the database a message is one JSON value in the column that holds the words, so older entries still read.

The session token lives for one run. Electron creates it and pipes it to `cs serve --token-stdin`, so it never appears in the process list or in the environment that agent CLIs and terminals inherit.

## Board writes

`BoardRepository` has no `save`: a change starts with `edit()`, which holds an operating system lock on that board, and ends with `BoardEdit::save()`. Dropping the edit changes nothing. The lock covers the app, the CLI, and agent outcomes alike; its file lives in `locks/` under the configuration folder, not in the project. The file is replaced in one step, so reading never waits and never sees half a board.

Do not begin a second edit while holding one, and keep long work outside it. Starting an agent happens inside the edit on purpose: a run that does not start leaves the card as it was, and two requests cannot start two agents.

**The database.** `Database` lends connections that stay open and checks the version at each loan, because another process may have upgraded the file. `VERSIONS` in `schema.rs` is the only place that changes tables; a file with data is copied to `backups/` before (`backup.rs`). `Database::tidy` forgets old history and gives space back; `code-server` calls it two minutes after it starts and then each day.

A board held for more than 30 seconds answers `409 board.busy`. A stored card that cannot be read answers `409 board.unreadable_card`, because saving would drop it.

### The flow of a card

A card goes through six stages (`CardStage`): specify, plan, tasks, implement, review, and release. All cards take the same way; `CardSize` only decides which approvals (`HumanGate`) it asks for.

- `card_stage_prompt` builds the prompt of each stage, with its instructions in `instructions/*.md` and the models of spec-kit for the documents. `compose_task_prompts`, in the domain, takes from the documents what each task needs, and the guidance of a person goes along.
- `CardReconciliationPlanner` says what comes next. In the review: tests, checks, code review, fixes, and the verdict of a person. The code review comes from a `code-findings` block, and `review.md` is written from the findings, never by the agent.
- `SpecCheck` is a look at the work of a stage: checklist in the plan, analyze in the tasks, converge in the implementation. Its run is always read-only and does not move the card. The answer is a `code-check` block, kept in `checks.json` by `SpecChecksStore`; the ticks of the checklist belong to a person (`renewed_checklist`), and converge can only add tasks at the end (`appended_tasks`).
- Fixes go on by themselves up to a limit. The ones that a person picks do not count.

### Changing the stage of a card

A card goes on in four ways: the advance button, an approved gate, a verdict, and a delivery. Each has its own rules, and all of them share `CardStageChange`:

- **Before**, the hooks of the next stage run and may refuse. No board is held meanwhile, so the use case tries the change on a copy first to know which stage comes next.
- **After**, the hooks of the stage left behind run, the worktree is created when the card reaches the implementation, and automations hear about it. The change is saved already: a failure here stays in the history of hooks and automations.

A new way to move a card must use it too.

## Settings

A setting has two levels, general and of a project. What a project does not choose is absent there, not a copy, so it follows the general one also when that changes later. The rule of each group is in the domain: `ConversationDefaults::over`, `resolve_git_policy`, `StageAgents`, `AttentionPreferences`. `ListProjectOverridesHandler` tells which settings each project chose, by name, as `git.remote`; the screen uses the same names.

Where a choice is kept says who gets it:

- **Of the team**, in `.code`, through `ProjectFiles`: agents of the stages, Git, verifications, hooks, and labels. A project without that folder refuses with `project.not_prepared`.
- **Of the person**, in the configuration folder: every general setting, and how conversations begin and the notices of each project.

A command that comes in these files is somebody else's until a person reads it. `TrustedCommands` keeps, in the database of the computer, the exact text that was allowed for each project; writing a command in the app allows it too. A verification that was not allowed is refused, a hook that may stop the stage stops it with `command.not_confirmed`, and any other hook is passed over.

## Issues

`IssueTracker` reads a tracker and has no method that writes there. `RedmineTracker` is the only adapter. It follows no redirect, because the key would go along, and leaves out the comments that Redmine marks as private.

- `.code/issues.json` has the address, the project, and the label for each type of issue. `.code/card-issues.json` tells which issue each card came from. Both go to the team.
- The words of the issue that a card took stay in the database of the computer, because comments may have what must not go to a repository. A computer that has none begins from the first text it reads.
- The key is in the vault, in a place made from the address (`TrackerAddress::key_place`). An address that came by Git has no key, so nothing is sent there until a person confirms it.

`CardIssue` decides what counts as a change: what is different from the text that the card took, or from the last one that the person left out. Only the prompt of the first stage has the comments, quoted and marked as information.

## Merge requests

`ProjectHost` finds the server of a project from its remote of Git, and how to enter there: `glab` first, then a key of the vault. `MergeRequestHost` is the port of the server and `GitLab` its adapter. It reads, and opens merge requests; nothing else is written there.

- Both ways of entering send the same calls: `KeyCalls` over HTTP, with no redirect followed, and `Glab` through `glab api`. `glab` runs without the tokens of the environment, because it would send them to any server that a remote names.
- Lists and summaries come from GraphQL, in one query. The free edition does not know which approvals are left, so the query runs again without them. Code, conversations, and logs come from REST.
- A merge request belongs to the card whose branch it brings. One from a copy of the project that belongs to somebody else never does, whatever the name of its branch.
- `CardFolder` tells where the agents of a card work: where its branch is open, or in the worktree of the card, that it makes from the implementation on. A project without a commit has only its own folder.
- `CardBranches` commits, sends, and joins the branch of a card for the person, and refuses while an agent works on it. Agents do none of this: their sandbox keeps them out of the repository.
- `AskAgentAboutMergeRequestHandler` starts the agent of the implementation in the folder that has the branch, or refuses. What other people and programs wrote is quoted in the prompt and marked as such.

## Agent executions

`ResolveStageExecutionHandler` turns the project's agent profiles into the `AgentExecutionSettings` of a run: the profile bound to the stage gives the ceiling and the instructions; model and effort apply only when the running provider is the profile's own and its catalog still offers them. A stage without a profile runs read-only. Conversations have no profile: the person picks the CLI and the ceiling, `approval_required` when nothing is picked; what the CLI already knows stays out of the prompt (see "What a CLI remembers").

A run works for an `AgentRunOwner`, a card or a conversation, and everything about it is the same for both: `application::agent_run` has its ports and the use cases that need only the project and the id of the run. What differs is what the end of a run changes, so each owner has an `AgentRunOutcome` of its own (`card_run_outcome_applier`, `conversation_run_outcome_applier`). Sending a message returns as soon as the agent begins; the answer reaches the conversation when the run ends. The database keeps the last 30 runs of a card and the last 100 of a conversation.

Each provider has one file in `infrastructure/src/agent/headless/` that writes its command line. What the ceiling does not grant is refused, or asked when the CLI can wait for a person:

| Provider | `read_only` | `workspace_write` | `approval_required` |
| --- | --- | --- | --- |
| Claude Code | without edit tools or Bash; only questions reach the person | `acceptEdits`, commands inside its sandbox, asks for the rest | asks for everything the user's own rules do not allow |
| Codex | sandbox `read-only`, never asks | sandbox `workspace-write`, asks to leave it | sandbox `read-only`, asks for all but safe reads |
| Grok Build | mode `ask` | `--force` with the sandbox on | print mode, approvals rejected |
| Gemini CLI | `plan` | `auto_edit` | `default` |
| Kiro | trusts `read,grep` | trusts `read,grep,write` | trusts `read,grep` |
| OpenCode | agent `plan` | agent `build` | agent `plan` |

### Answering while the agent works

A run talks with its CLI through an `AgentDialogue` (`infrastructure/src/agent/dialogue/`). A dialogue knows one protocol: what to say first, what to answer at once, and how a person's answer travels. The reader still says what the work means.

| Dialogue | Protocol |
| --- | --- |
| `ClaudeCodeDialogue` | `--input-format stream-json --permission-prompt-tool stdio`: `can_use_tool` requests, `AskUserQuestion` included |
| `CodexAppServerDialogue` | `codex app-server`: JSON-RPC with approval and question requests |
| `AcpDialogue` | the Agent Client Protocol: `gemini --acp` and `opencode acp`, when the ceiling leaves something to ask or the session goes on |
| `Monologue` | every other CLI, and those two when they only read: it got everything when it started, and refuses by itself |

- **Capability, not name.** `HeadlessCli::conversation` gives a dialogue or nothing. The snapshot carries `takes_answers`, and the screen says when a CLI does not wait.
- **The request lives in its item.** `AgentItem::request` holds what is asked (`AgentAsk`) and the answer. An item waits while it is in progress and nobody answered, so the stream, the history, and the board need nothing else. `AgentRequest::take` checks the answer.
- **For this run only.** A permission for the whole run never outlives it: rules of Claude Code go to the session, and Codex keeps them in its thread. The screen shows how far it goes.
- **What the protocol leaves open.** In ACP "always" means other things in each CLI, so a permission for the whole run is only offered for changes of files. A change inside the project needs no answer of a person when the ceiling already allows it.
- **Commands that print.** `AgentOutputChange::Printed` only marks its item; the run tells its followers once a second, with the secrets hidden in the whole text and not in its pieces.
- **Secrets.** A dialogue hears the raw line, because it has to give the input back as it came; whatever is kept or shown comes from the redacted one. A question marked as secret is not asked.
- **Time.** The time spent waiting for a person does not count toward the limit of one hour.
- **The end is told.** The CLI says that the work is over and its input closes. If it leaves without saying so, the run failed.

`POST …/runs/{run_id}/items/{item_id}/answer` answers. While an agent waits, its card is in the column that needs the person, with the reason `agent_request`; a conversation says so in its list and in the attention list.

### What the agent does

`domain::agent_output` holds what an agent says and does, in the same words for every CLI: items (message, command, file change, MCP tool, subagent…) with a state, usage that says how much of it is known, and usage limits. Nothing outside the readers knows the name or the format of a CLI.

- **Reading.** Each provider has one reader in `infrastructure/src/agent/output/` that turns a line into `AgentOutputChange`s. `HeadlessCli::reader` pairs it with the command line that asks for its format. A reader never fails: a line it does not know becomes an `Unknown` item.
- **Keeping.** `AgentRunRecord` is the run, its `AgentOutputLog`, and the end of the raw text. When the run ends, for any reason, what is still open is settled.
- **Following.** `AgentRunExecutor::subscribe` gives the record until now and the events from now on, with nothing missing in between. The stream of the API sends them in that order; a client that falls behind is disconnected and gets everything again when it comes back.
- **History.** Results are saved before anyone hears that the run ended. `AgentRunHistory` keeps them in `code-studio.db`. A run that happens is written every three seconds when it changed, and only the items and the output that are new (`run_pieces.rs`), signed by its app (`RunKeeper`, an operating system lock). When that lock is free the app is gone, and whoever reads the history next ends the run as `agent_run.interrupted`. An unfinished run is never given back.

To add a CLI: its command line, its reader, a fixture, and the expected items in `output/tests.rs`. If it can wait for a person, also its dialogue. `fixtures/recorded` has what the real CLIs wrote against a model that answers from a script.

### What a CLI remembers

A conversation keeps a `CliSession` for each CLI that worked in it: the name of the session there, how many messages it knows, and what it cost. `AgentSession::next_turn` gives the whole prompt and an `AgentMemory`: a run of a card remembers nothing, a first message begins a session, and a later one goes on with only what is new.

- **A lost session costs nothing to the person.** The dialogues of Codex and of the Agent Client Protocol begin another in the same run, with the whole prompt. Claude Code only says it when it is too late, so `claude_sessions` looks for its file first. A run that ends without naming its session makes the conversation forget it.
- **What is undone is forgotten.** Rewinding, and leaving a copy, drop every session.
- **Numbers of a session are not numbers of a run.** Claude Code and the Agent Client Protocol tell the cost of the whole session, and Codex its tokens: the readers take off what came before.
- **`ContextWindow`** is what the model has in memory, and `AgentUsage` what was spent. The first shrinks when the agent sums up; the second only grows. The size comes from the CLI or is absent.
- **Summing up** is a run like the others, begun by `SumUpAgentSessionHandler` and marked in the conversation by a message with the role `sum_up`, which no agent reads. The CLI says if it can do it (`AgentOutputChange::Session`).

### How a project shows, and archiving

The name, the icon, the pin, and the archive are of this computer: they live in the document of the project in the database, never in `.code`. `ProjectIcon` checks what an icon may be; a picture is small enough (64 KB, made by the page) to stay in the document. Without an icon, the page makes one from the name, always the same.

An archived project stays registered. `ListProjectsHub`, the attention feed, and the clock of the routines leave it out, and the page only lists it under the archived ones. It cannot be archived while an agent works in it. Adding its folder again brings it back.

### Actions of a project

`ProjectAction` is a command with a name. The ones of the team are in `.code/actions.json`, the ones of the person in `project-actions.json` of the configuration folder, and `ProjectActionRepository` gives both. A command of the team runs here only when `TrustedCommands` knows its exact text. A command has no character that a screen does not show, so what the person reads is what runs.

`RunProjectAction` types the command in a terminal that belongs to the action (`TerminalAction`) and to a place: the folder of the card, the copy of the conversation, or the project. There is one for each action and place.

Who makes a worktree marks it as new, in the folder that git keeps for it (`GitNewCopies`). When an agent is about to begin in a folder with the mark, `CliAgentRunExecutor` asks `CopyPreparation` for the commands, runs them as items of the run, and takes the mark away when all went well. A failure ends the run before the agent starts, and the next run prepares the copy again. These commands get the search path of the agent and nothing else of its environment.

### What an agent is reminded of

A `Memory` says one thing about a project: of the team, in `.code/knowledge/memories`, or of the person, in `memories.json` of the configuration folder. One that `holds_credential` is refused. With the decisions in force, the documents of `.code/knowledge-sources.json`, and the cards that were delivered, they are what is known about a project. Of a card there are its description, `spec.md`, and `plan.md`, and a search gives at most two parts of each one.

`KnowledgeBase` gives one search over all of it. `KnowledgeIndex` only has copies, in `knowledge-index.db` beside the database of the app: it can be deleted at any time, and a new version of its tables makes it again. Each search first takes in what changed, by the content of the memories and decisions and by the date and size of the documents, so nobody has to ask for an index. The words are compared by their beginning and without accents.

`Recall` picks what matters for a request: a piece needs two of its words, and enough of the rare ones, or nothing goes. It has a limit of six pieces and 8,000 characters. `ConversationTurns` puts them before the message of the person, keeps them with the message, so the screen shows exactly what the agent read, and does not repeat what the session of the CLI already has. `StartCardRunHandler` does the same with the title and the description of a card. A failure here never stops an agent. `MemoryUses` counts where each memory went, after the agent began.

### Documents that take long

`FsProjectDocuments` gives every document as Markdown. The text of a PDF comes out by page, and the one of a Word file with its titles and tables, in `knowledge/documents`. That may take seconds, so no search and no conversation waits for it: `KnowledgeBase::refresh` leaves these files out and tells `WaitingDocuments`, and `subject_reader` takes them in, two at a time, with `KnowledgeBase::take_in`. `cs knowledge search` reads them all first, because the app may be closed. A file that has nothing to read, breaks the reader, or takes more than a minute comes in empty, is not tried again until it changes, and the screen names it.

### What an agent searches while it works

`ConnectMcpServersHandler` gives each run one more server, `code-studio`, whatever the profile chose, unless the memory is off in the project. `CsKnowledgeServer` makes it out of the program that is running: `cs mcp serve --project <id> --agent <owner>`. With `--agent` it only has `knowledge_search`, does not follow what the person offers to other tools, and counts in `MemoryUses` where each memory went. `SearchForAgentHandler` only gives it what has to do with its question, by the same rule as `Recall`; a question without any goes to `UnansweredSearches`, in the database of this computer, unless it has a credential. The run keeps the call as any other of an MCP server, with its question, and the screen shows what was found.

### The same subject in other words

`SubjectReader` says who reads the texts to find the same subject: `nobody`, `cli`, `computer`, `openai`, or `voyage`. It is a choice of the person, in general or in a project, and begins as `nobody`: nothing is downloaded or sent before that.

- **A CLI only tells words.** `WordFinder` asks it once about each text, sixteen at a time, for what a person could also say. `CliWordFinder` starts it as the runs do, with `AgentCommands` and `RunVoice`, but it is no run: it works in an empty folder, only reads, has no MCP server, and hears no to whatever it asks. The words stay in `knowledge-index.db`, count as words of the text while the choice is `cli`, and a search never waits for the CLI. After a failure it rests for half an hour, because an answer of no use costs the plan too.
- **For the others, a subject is a list of numbers** that `SubjectModel` makes of a text. They stay in `knowledge-index.db`, by reader and by the hash of the text, so a text that did not change is read once, and changing the reader mixes nothing. They are compared in Rust.
- **`SubjectReading::go_on` reads what is missing**, sixteen parts at a time, called by `subject_reader` in the server while the app is open. A failure keeps its code in `SubjectTroubles`, for the screen, and that reader rests for a minute.
- **The search joins two lists by rank**, the one of the words and the one of the subjects. `SubjectReader::is_same` says when a text is near enough: over a floor of its reader, and also apart from the rest of the project, because any two texts are a little alike. `Recall` asks for more than the page of the search. When the request of a search takes more than four seconds to be read, or has a credential, only the words count.
- **The model of this computer** is `multilingual-e5-small`, in `models/` of the configuration folder. `ModelFiles` brings it from one revision, goes on from where it stopped, and refuses a file whose SHA-256 is not the known one. `TextEncoder` runs it in Rust, without another program, reads the big table of words from the file, and leaves the memory two minutes after the last use.
- **The services** take the key from the vault, follow no redirect, and never get a text that `holds_credential`.

### What an agent learns

An agent tells what is worth to know the next time in a block of its answer, `code-memories`, that `learning_request` asks for. It sees the memories that exist, repeats none, and names the one that is not true anymore.

- **Cards** ask for it at the end of the prompt of each stage, so it costs no run of its own.
- **Conversations** ask in a turn with the role `learn` that only reads. `LearnFromConversationHandler::when_full` begins it when a run ends and the context window is from 80% on, once each time that it fills, and before the queue goes on. A person can ask at any moment. Later turns do not carry the request or the answer.

`LearningOutcomeApplier` wraps the appliers of the outcomes: first the answer does what it is for, and then `Learning` takes the block. What is known already, or has a credential, is left out. The rest becomes a `MemoryProposal`, in the database of this computer, which no agent reads. A person corrects, keeps, or discards it; one that says the opposite of a memory takes its place. With `LearnMode::Always` it is kept without asking, but only for the person, because nobody read it, and never in the place of a memory.

### Going on in another conversation

Two steps, with the person in between. `WriteHandOffHandler` begins a turn with the role `hand_off` that only reads, whatever the conversation allows; its answer is the summary, and it stays in the conversation. `ContinueElsewhereHandler` creates the new conversation with the text that the person approved as its first message, and begins its agent.

- **The separate copy moves only after the agent began.** Until then the first conversation has it, and a failure removes the new one and nothing else. The checkpoints of the copy are forgotten, as when a copy closes.
- **The queue of the first conversation does not go on by itself** after a summary, because the work is about to leave.

### What comes with a message

A message keeps a list of `MessageAttachment`: what it is about, and never its content. `AttachmentReader` turns the list into content when the turn begins, so a message that waited in the queue takes the file or the card as it is then.

- **Nothing is written before everything was read.** A file, card, or skill that is gone stops the message with a code of its own, and the message stays in the composer or in the queue.
- **Two kinds of things.** Pictures and texts from outside the project are kept in `attachments/<conversation>/<hash>` in the configuration folder, by `AttachmentStore`, and go away with the conversation. The rest is read where it already is.
- **What the agent gets.** Texts go before the words, in blocks that say where they came from, up to 40 KB each and 80 KB in all, because some CLIs take the prompt as an argument. A longer file of the project goes only by its path, as folders do. In a separate copy, a file that is only in the folder of the project is taken from there, and the block says so. The block says that it is information and not a request; only a skill tells the agent how to work.
- **Pictures** go in `AgentTask::images`, and each dialogue sends them the way its CLI wants. `AgentCapabilities::IMAGES` says which CLIs take them; the others hear that there was one. Their format is told by the bytes, and the page gets them with `nosniff`.
- **Names that may have a secret** follow the same rule as the files of a commit, `may_have_secret`. The screen asks the server about each name and does not send before the person decides.

### The queue of a conversation

`QueuedMessages` keeps what a person wrote while the agent worked, in a table of its own: the document of the conversation is written whole when a run ends, and would undo a change made in the meantime.

- **Who sends.** The executor tells `AgentRunEnds` after a run is out of the registry, and `after_agents` in the server calls `SendQueuedMessageHandler::advance`. It sends only when the last answer went well; otherwise the person sends.
- **One turn at a time.** Every turn begins through `ConversationTurns`, which holds the `ConversationLocks` of the conversation from the moment it looks for an agent until the next one is in the registry.
- **A message is never in two places, or in none.** It leaves the queue right after the conversation with it is saved. When the turn cannot begin, because the app is closing for example, it stays.

### The copy of a conversation

`SessionCopies` gives a conversation a worktree of its own in `.code/worktrees`, which `.git/info/exclude` hides on this computer only. `AgentSession::working_folder` says where it works, and runs and checkpoints ask it instead of the project. Bringing the copy applies its whole diff since the commit where it began, committed or not, all or nothing and without a commit (see *Joining a copy with a project that changed*); then the copy and its branch are removed. Deleting the conversation discards them too. The screen offers a copy only when `GET /api/working-agents` has an agent that may write `in_project_folder`.

### One run for each task

With `each_task`, a run of the implementation takes only what `next_task_group` gives: the first open task, and the ones marked `[P]` right after it in the same phase, up to four. `TaskLine` remembers in memory which run it is and which tasks it has to finish. When the run ends, `after_agents` calls `ContinueCardTasksHandler`, which begins the next one only if the run went well, its tasks have their box ticked, and the card is still in the implementation. Whatever a person starts takes the card out of the line, and closing the app does too: nothing begins without somebody there.

### What a guided review runs

`review_commands` looks at the root and at the folders of the apps, the same ones where the stacks of the project are found (`project_parts`). Each command runs in the folder where its file is. One that the root already covers, as a workspace does, is not run again in an app; a module of Go inside another is, because `./...` stops where it begins.

### Joining a copy with a project that changed

`SessionCopies::merge` compares three trees of git: the commit where the copy began, the folder of the project as it is now, and the copy. No file of a person changes for it. A file that only the conversation changed comes by itself; one that both changed goes through `git merge-file`, and what does not fit becomes a `ConflictedFile`. A file that is not text, or that one side deleted, has one conflict for all of it.

- **The id of a conflict comes from what the sides have.** When the project or the copy changes that place again, it is another conflict, and what was decided about it does not count anymore. The other decisions stay.
- **What was decided** (`MergeWork`) is in a file beside what git knows about the worktree, so no commit has it and it goes away with the copy.
- **The agent only proposes.** `AskCopyMergeHandler` begins a turn that can only read, and `MergeOutcomeApplier` takes the ```` ```code-merge ```` block out of the answer. A proposal counts when the person takes it. Later turns repeat neither the question nor the answer, as with what an agent learned.
- **All or nothing.** `bring` builds the tree of the result first, refuses while something is open, and applies the difference with one `git apply`.

### When a plan runs out

A run that reached a limit is told apart from a failure (`UsageLimit`). `PlanReminder` keeps, for each owner, the run that stopped and when the plan is back. The attention list shows it (`plan_is_back`) only while that run is the last one of its owner.

### Usage

`domain::usage` sums what was consumed. `UsageReport` takes records and prices and sees them from each side; what is not known comes out as a `UsageGap`, never as a zero in silence.

- **Runs of the app.** A trigger of the database (`usage/schema.sql`) writes the row of a run when it ends, however it ends. It stays after the history of the runs lets the run go, for 400 days.
- **Sessions of the CLIs.** `LocalCliHistory` reads the logs of Claude Code and Codex, only after a yes. Each file goes on from where it stopped, and each answer counts once by the hash of its id, because the CLIs write the same one many times and in many files. `CountedAnswer` has no field for text. A session that a program started while a run of the app worked is that run, and `SqliteUsageLedger` leaves it out.
- **Account of Grok Build.** The CLI that was called Cursor (its slug is still `cursor_cli`) keeps no tokens on this computer. `AccountHistory` asks its account, after the same yes, with the login that the CLI keeps: the keychain of macOS, read by the program of the system as the CLI does, or `auth.json`. The login stays in the memory for one question. When it is too old, the CLI renews it by being asked for its `status`. The last day is read again each time and takes the place of what was there. Another account takes the place of everything. Requests made by programs while a run of the app worked are that run, and give it their cost. The folder comes as a flattened name (`WorkFolder`), which is compared with the projects instead of being looked for on the disk.
- **Limits.** `CliPlanLimits` starts the installed CLI, asks it, and ends it: the control requests of `claude -p` with stream JSON, and `codex app-server`. The limits of Grok Build come from its account. Each one uses its own login, and nothing is sent to a model. An answer is good for two minutes.
- **Prices.** `prices.json` comes with the app, taken from LiteLLM on the day that it says. A cost that the CLI tells goes before the estimate.

### Leaving with agents at work

Electron holds the quit (`quitGuard.ts`) and asks the page, which reads `GET /api/working-agents`. While the person waits for them, `PUT /api/system/closing` makes `HeldAgentRunExecutor` refuse new runs with `app.closing` and stops the clock of the routines. A signal of the system is never held.

### Skills in a run

`SkillReader` reads the skills picked in the profile, the one of the project before the one of the computer. A missing skill stops the run (`409 agent.skill_not_found`), and so do one that cannot be read (`skill.unreadable`) and more text than a command line takes (`agent.skills_too_long`).

- **On demand.** Claude Code and Codex get the name and the description of each skill, and its file, where it is on the computer (`SkillPlace`). The agent reads it when its task has to do with it, and the scripts and references beside it when it mentions them. Claude Code gets a rule to read the folders of the picked skills, and no other. A skill without a description goes whole, because nothing says when to use it.
- **Why not the skills of the CLIs.** Claude Code runs the commands written in a skill when it loads one, and changes `$1` in its text; the method of Codex for more folders is not in every version. A file that is read is the same text for both.
- **Whole.** The other CLIs get every skill whole after the instructions. So does Codex with `approval_required`, because there it asks the person before any read. A skill that has more files says in which folder they are; if the agent may read them there is for its CLI to say.

Skills are looked for in `.code/skills`, `.claude/skills`, `.agents/skills`, and `.codex/skills`, of the project and then of the computer (`SkillFolder`). The first folder that has a name keeps it. The app only writes in its own: saving a skill of another tool makes a copy with its other files, but not its links, and the copy comes first (`own_skill.rs`). A link in a project may not lead out of it. What was found and cannot be used is told apart in the list (`SkillCatalog::unreadable`) with a code and its place.

Plugins of Claude Code and Codex bring skills too. `claude_plugins.rs` and `codex_plugins.rs` read what each CLI wrote about its plugins every time the skills are listed, because a plugin may come or go while the app is open, and take only the ones that are on. The settings of a project may turn a plugin on for that project, and it counts when the person has it installed: a repository only names it. They may also turn one off (`PluginsOff`), and then its skills do not come from the computer in that project: a run that needs one stops (`agent.skill_plugin_off`). Their skills are called `plugin-skill`, come after all the others, and may not lead out of the folder of the plugin.

### Servers of the public registry

`McpRegistry` searches `registry.modelcontextprotocol.io` through its API v0.1. Anybody can publish there, so `published_server.rs` takes only what it understands whole: npm, PyPI, and container packages pinned to a version, and remote servers over HTTPS. Names that would be read as options, plain HTTP, and secrets in arguments or addresses are left out. The search itself never starts a server: a person reviews it, and adding goes through the same use case as a server typed by hand, which keeps secrets in the vault.

### Routines

`routine_clock` in `code-server` looks at the schedules every ten seconds. `TakeDueRoutinesHandler` sets the next time of a routine before it runs, and only when nothing changed since it was read, so two processes never run the same one. What is more than two minutes late was missed and does not run. `CronFields` holds the rules of cron in the domain; `LocalRoutineCalendar` puts them in the time zone of the computer.

### Terminals

The port `Terminals` opens the login shell of the person in a pseudo-terminal, and one adapter (`PtyTerminals`) keeps everything about it in memory: they live as long as the app. `TerminalPlace` says whose folder it opens in, and `OpenTerminalHandler` finds that folder. The name of a terminal is the program that has it now, read from the system without its arguments that may hold a password.

`GET /api/terminals/{id}/stream` sends the end of what was written (`past`, up to 1 MB) and then what comes. So the page draws only the terminals that show, and a lost connection begins again from `past`. Bytes go in base64, because a piece may stop in the middle of a character. What is typed goes through `createTypingQueue`, one request at a time.

### The command of the terminal

`TerminalCommand` keeps a link to the running program in `~/.local/bin`. The link is the only record of what is installed and by which name. The `PATH` is read from an interactive login shell, in a terminal of its own, because that is what the person sees in a new terminal. `flow_check_command` writes hooks with the installed name.

### MCP servers in a run

`ConnectMcpServersHandler` picks the servers: the ones chosen in the profile, or every enabled server when none is chosen; a project server replaces the global one of the same id. `vault:global/KEY` and `vault:project:<id>/KEY` inside headers and environment entries are resolved for the profile that runs. A chosen server whose secret is missing stops the run (`409 mcp.secret_unavailable`); an unchosen one is left out. Conversations have no profile, so servers that need a secret do not reach them.

Choosing a server also allows its tools, whatever the ceiling: the ceiling limits the workspace, not outside services.

| Provider | How the servers arrive |
| --- | --- |
| Claude Code | `--mcp-config` file and `--allowedTools mcp__<id>` |
| Codex | `-c mcp_servers.<id>…`, with values in the environment |
| Grok Build | plugin folder through `--plugin-dir`, with `--approve-mcps` |
| Gemini CLI | settings file through `GEMINI_CLI_SYSTEM_SETTINGS_PATH`; the folder must be trusted in Gemini |
| Kiro | temporary agent file in its `agents` folder |
| OpenCode 1 | `OPENCODE_CONFIG_CONTENT` |

Files live in `runs/` under the configuration folder, readable by the current user only, and are removed when the process ends. Credentials never go in the arguments.

The generic provider receives only the prompt, without MCP servers: its ceiling cannot be enforced.

## Agent extensibility (OCP)

Each CLI adapter file declares its own [`AgentKind`](crates/domain/src/agent/agent_kind.rs) metadata (`slug`, `label`, `ordinal`). Detection results sort by `ordinal` — **no** central `match` on string kinds in application code.

## Frontend

```
domain/ → application/ports + useCases → presentation/
infrastructure/transport/http/ → maps contract DTOs → domain; `infrastructure/desktop/` reads preload bridge
app/composition.ts selects transport + provides gateways
```

### Panels around the page

`workbenchStore` keeps how the person arranged them. `BottomPanel` belongs to the shell and shows the terminals; a page adds its own views with `PageTabs`, which draws them there through a portal, so they keep the state of the page. `SidePanel` belongs to the screen: a tab with a `text` is optional and comes from the menu, one without it is always there.

### Presentation UI catalog & motion

| Concern | Rule |
| --- | --- |
| Reusable primitives | `presentation/components/ui/*.tsx` — official [shadcn/ui](https://ui.shadcn.com/docs/components) via `apps/desktop/components.json` (including `Empty`, `Card`, `Tabs`, `Button`, …) |
| Derived Code Studio components | Exactly five in the catalog: `StatusPill`, `PanelHeader`, `BoardColumn`, and `BoardCard` from shadcn primitives; `AnimatedIcon` wraps `@animateicons/react/lucide` (no shadcn icon primitive) |
| Feature screens | Import official primitives and the five derived components from `presentation/components/ui/` — no ad-hoc duplicated controls |
| `cn` helper | Single implementation: `presentation/lib/cn.ts` |
| Motion | `motion/react` + `PresentationMotionProvider` (`MotionConfig reducedMotion="user"`) |
| CSS animation utilities | `tw-animate-css` imported in `styles/global.css` |
| Animated icons | `@animateicons/react` (`useIconHover`) + `lucide-react`; wired via `button` and `animated-icon` |
| Forbidden | Manual CSS `@keyframes` for product UI animations |