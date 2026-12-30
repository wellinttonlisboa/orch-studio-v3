import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type {
  AgentItem,
  AgentRunEvent,
  AgentRunOutput,
  AgentRunSnapshot,
  AgentUsage,
} from "@/domain/agentRun/agentRun";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type { AgentSession, AgentSessionMessage } from "@/domain/agentSession/agentSession";
import type { MessageAttachment } from "@/domain/agentSession/attachment";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import type { ProjectAction } from "@/domain/projectAction/projectAction";
import type { ConversationChoices } from "@/domain/settings/conversationDefaults";
import { Conversation } from "@/presentation/features/sessions/Conversation";
import { NewConversation } from "@/presentation/features/sessions/NewConversation";
import { useMessageInboxStore } from "@/stores/messageInboxStore";

const navigate = vi.fn();
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/">{children}</a>,
  useNavigate: () => navigate,
}));

const usage: AgentUsage = {
  inputTokens: 10,
  cachedInputTokens: null,
  outputTokens: 2,
  reasoningTokens: null,
  costUsd: null,
  coverage: "partial",
};

const run = (own: Partial<AgentRunSnapshot> = {}): AgentRunSnapshot => ({
  id: "r1",
  cardId: null,
  stage: null,
  providerSlug: "codex",
  status: "completed",
  takesAnswers: true,
  waitsForPerson: false,
  startedAtUnixMs: 1_000,
  finishedAtUnixMs: 19_000,
  ...own,
});

const command: AgentItem = {
  id: "i1",
  parentId: null,
  kind: { type: "command", command: "pnpm test", exitCode: null },
  state: "in_progress",
  output: "",
  request: {
    ask: { type: "permission", reason: "", forRun: { type: "none" } },
    askedAtUnixMs: 1_000,
    answer: null,
  },
  startedAtUnixMs: 1_000,
  finishedAtUnixMs: null,
};

const output = (own: Partial<AgentRunOutput>): AgentRunOutput => ({
  run: run(),
  items: [],
  usage,
  context: null,
  limit: null,
  model: "gpt-codex",
  raw: "",
  failure: null,
  ...own,
});

const session = (own: Partial<AgentSession> = {}): AgentSession => ({
  id: "s1",
  projectId: "p",
  title: "Swap the date library",
  providerSlug: "codex",
  permission: "approval_required",
  copyBranch: null,
  canSumUp: false,
  queue: [],
  status: "idle",
  messages: [
    {
      role: "user",
      content: "Which screens use it?",
      createdAtUnixMs: 1,
      runId: "r1",
      attachments: [],
      recalled: [],
    },
    {
      role: "assistant",
      content: "Three screens.",
      createdAtUnixMs: 2,
      runId: "r1",
      attachments: [],
      recalled: [],
    },
  ],
  run: null,
  createdAtUnixMs: 1,
  updatedAtUnixMs: 2,
  ...own,
});

const other: WorkingAgent = {
  run: run({ id: "r9", status: "running", startedAtUnixMs: Date.now() - 60_000 }),
  conversationId: "s9",
  projectId: "p",
  projectName: "demo",
  title: "Fix the login",
  inProjectFolder: true,
  doing: null,
};

let tell: ((event: AgentRunEvent) => void) | undefined;
const agentSession = {
  kind: "test",
  getAgentSession: vi.fn(),
  listAgentSessions: vi.fn(),
  createAgentSession: vi.fn(),
  sendAgentSessionMessage: vi.fn(),
  readImage: vi.fn(),
  deleteAgentSession: vi.fn(),
  stopAgentSession: vi.fn(),
  sumUpAgentSession: vi.fn(),
  writeHandOff: vi.fn(),
  learn: vi.fn(),
  continueElsewhere: vi.fn(),
  listRuns: vi.fn(),
  getCopyChanges: vi.fn(),
  closeCopy: vi.fn(),
};
const agentRun = {
  kind: "test",
  getRunOutput: vi.fn(),
  answerRequest: vi.fn(),
  listWorkingAgents: vi.fn(),
  subscribeRunEvents: vi.fn((_project, _run, onEvent) => {
    tell = onEvent;
    return () => undefined;
  }),
};
const nothing: ConversationChoices = { provider: null, permission: null, separateCopy: null };
const copyMerge = { read: vi.fn(), choose: vi.fn(), startOver: vi.fn(), ask: vi.fn() };
const settings = { kind: "test", getConversationDefaults: vi.fn() };
const defaults = (own: Partial<ConversationChoices>) =>
  settings.getConversationDefaults.mockResolvedValue({
    own: nothing,
    inEffect: { ...nothing, ...own },
  });
const sees = (images: boolean) => ({ capabilityProfile: { capabilities: { images } } });
const projectFiles = {
  kind: "test",
  findProjectFiles: vi.fn(),
  namesWithSecrets: vi.fn(),
};
const attachedFiles = { read: vi.fn() };
const messageQueue = { kind: "test", change: vi.fn() };
const install: ProjectAction = {
  id: "install",
  owner: "team",
  name: "Install",
  command: "pnpm install",
  icon: "package",
  shortcut: null,
  main: false,
  onNewCopy: true,
  trusted: false,
};
const projectAction = { list: vi.fn(async (): Promise<ProjectAction[]> => []) };
const project = { trustCommand: vi.fn(async () => undefined) };
const knowledge = {
  kind: "test",
  listProposals: vi.fn(async (): Promise<MemoryProposal[]> => []),
  keepProposal: vi.fn(async () => undefined),
};
const gateways = {
  knowledge,
  projectAction,
  project,
  agentSession,
  copyMerge,
  messageQueue,
  projectFiles,
  attachedFiles,
  board: { kind: "test", getBoard: vi.fn().mockResolvedValue({ projectId: "p", cards: [] }) },
  issue: { getSource: vi.fn().mockResolvedValue(null) },
  agentRun,
  agent: {
    kind: "test",
    subscribeAgentsChanged: () => () => undefined,
    detectInstalledAgents: () =>
      Promise.resolve({
        agents: [
          { kind: "claude_code", displayName: "Claude Code", installed: true, ...sees(true) },
          { kind: "codex", displayName: "Codex", installed: true, ...sees(false) },
        ],
      }),
  },
  settings,
  sessionDurable: {
    kind: "test",
    listCheckpoints: vi.fn().mockResolvedValue([]),
    listSideChatMessages: vi.fn().mockResolvedValue([]),
  },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show(page: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={client}>{page}</QueryClientProvider>);
}

beforeEach(() => {
  vi.clearAllMocks();
  defaults({});
  agentSession.getAgentSession.mockResolvedValue(session());
  agentSession.listAgentSessions.mockResolvedValue([]);
  projectFiles.findProjectFiles.mockResolvedValue([]);
  projectFiles.namesWithSecrets.mockResolvedValue([]);
  agentRun.listWorkingAgents.mockResolvedValue([]);
  agentSession.listRuns.mockResolvedValue([
    {
      run: run(),
      usage,
      context: null,
      model: "gpt-codex",
      actions: 6,
      changedFiles: 0,
      failure: null,
    },
  ]);
  agentRun.getRunOutput.mockResolvedValue(
    output({
      items: [
        { ...command, state: "completed", request: null, finishedAtUnixMs: 1_100 },
        {
          ...command,
          id: "i2",
          request: null,
          state: "completed",
          kind: { type: "message", text: "Three screens." },
        },
      ],
    }),
  );
});

describe("Conversation", () => {
  it("shows what the agent was reminded of", async () => {
    const [question, answer] = session().messages as [AgentSessionMessage, AgentSessionMessage];
    const piece: KnownPiece = {
      source: "memory",
      place: "m",
      heading: "",
      kind: "caution",
      text: "The library has no time zones.",
    };
    const messages = [{ ...question, recalled: [piece] }, answer];
    agentSession.getAgentSession.mockResolvedValue(session({ messages }));
    show(<Conversation projectId="p" sessionId="s" />);
    const notice = await screen.findByRole("button", {
      name: "Remembered 1 thing about the project",
    });
    expect(screen.getByText(piece.text)).toBeVisible();
    fireEvent.click(notice);
    expect(screen.getByText(piece.text)).not.toBeVisible();
  });

  it("folds the work of an answer and opens it", async () => {
    show(<Conversation projectId="p" sessionId="s1" />);
    expect(await screen.findByText("Three screens.")).toBeInTheDocument();
    const work = await screen.findByRole("button", { name: /Worked for 18 s.*6 actions/ });
    expect(screen.queryByText("pnpm test")).toBeNull();
    fireEvent.click(work);
    expect(await screen.findByText("pnpm test")).toBeInTheDocument();
  });

  it("shows the agent that waits and takes the answer to it", async () => {
    const live = run({ id: "r2", status: "running", finishedAtUnixMs: null });
    agentSession.getAgentSession.mockResolvedValue(
      session({
        status: "running",
        run: live,
        messages: [
          ...session().messages,
          {
            role: "user",
            content: "Swap it.",
            createdAtUnixMs: 3,
            runId: "r2",
            attachments: [],
            recalled: [],
          },
        ],
      }),
    );
    show(<Conversation projectId="p" sessionId="s1" />);
    await screen.findByText("Swap it.");
    act(() => tell?.({ kind: "output", output: output({ run: live, items: [command] }) }));
    fireEvent.click(await screen.findByRole("button", { name: "Allow once" }));
    await waitFor(() =>
      expect(agentRun.answerRequest).toHaveBeenCalledWith("p", "r2", "i1", { type: "allow_once" }),
    );
    expect(screen.getByPlaceholderText(/Answer above/)).toBeInTheDocument();
    fireEvent.change(screen.getByTestId("sessions-composer"), { target: { value: "And then" } });
    fireEvent.click(screen.getByRole("button", { name: "Queue" }));
    const message = {
      content: "And then",
      attachments: [],
      providerSlug: "codex",
      permission: "approval_required",
    };
    await waitFor(() =>
      expect(messageQueue.change).toHaveBeenCalledWith("p", "s1", { type: "add", message }),
    );
    // What was used until now counts too.
    expect(screen.getByTestId("run-usage")).toHaveTextContent("20");
  });

  it("sends with Enter to the CLI of the conversation, and starts a line with Shift", async () => {
    agentSession.sendAgentSessionMessage.mockResolvedValue(session());
    show(<Conversation projectId="p" sessionId="s1" />);
    const box = await screen.findByTestId("sessions-composer");
    fireEvent.change(box, { target: { value: "Go on" } });
    fireEvent.keyDown(box, { key: "Enter", shiftKey: true });
    expect(agentSession.sendAgentSessionMessage).not.toHaveBeenCalled();
    fireEvent.keyDown(box, { key: "Enter" });
    await waitFor(() =>
      expect(agentSession.sendAgentSessionMessage).toHaveBeenCalledWith(
        "p",
        "s1",
        { content: "Go on", attachments: [] },
        {
          providerSlug: "codex",
          permission: "approval_required",
        },
      ),
    );
    await waitFor(() => expect(box).toHaveValue(""));
  });
});

describe("Queue of messages", () => {
  const queue = ["Update the help text", "Compare the spacing"].map((content, place) => ({
    id: `q${place}`,
    content,
    providerSlug: "codex",
    permission: "approval_required" as const,
    attachments: [],
  }));

  it("goes on by hand after a failure", async () => {
    agentSession.getAgentSession.mockResolvedValue(session({ status: "failed", queue }));
    show(<Conversation projectId="p" sessionId="s1" />);
    const own = within(await screen.findByTestId("message-queue"));
    expect(own.getByRole("status")).toHaveTextContent("The queue stopped");
    fireEvent.click(own.getByRole("button", { name: "Go on" }));
    await waitFor(() =>
      expect(messageQueue.change).toHaveBeenCalledWith("p", "s1", { type: "send", id: "q0" }),
    );
  });

  it("changes, moves, and takes out what waits", async () => {
    const run2 = run({ id: "r2", status: "running", finishedAtUnixMs: null });
    agentSession.getAgentSession.mockResolvedValue(
      session({ status: "running", run: run2, queue }),
    );
    show(<Conversation projectId="p" sessionId="s1" />);
    const own = within(await screen.findByTestId("message-queue"));
    expect(own.queryByRole("button", { name: "Go on" })).toBeNull();
    fireEvent.keyDown(own.getByRole("button", { name: "Move message 1" }), { key: "ArrowDown" });
    const said = () => messageQueue.change.mock.calls.map(([, , change]) => change);
    await waitFor(() => expect(said()).toEqual([{ type: "reorder", ids: ["q1", "q0"] }]));
    await own.findByRole("button", { name: "Edit message 1" });
    fireEvent.click(own.getByRole("button", { name: "Edit message 1" }));
    fireEvent.change(own.getByRole("textbox"), { target: { value: "Another" } });
    fireEvent.click(own.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(said()).toHaveLength(2));
    expect(said()[1]).toMatchObject({ type: "rewrite", content: "Another" });
    fireEvent.click(own.getByRole("button", { name: "Take message 2 out" }));
    await waitFor(() => expect(said()[2]).toMatchObject({ type: "remove" }));
  });
});

describe("Going on in another conversation", () => {
  const asked: AgentSessionMessage = {
    role: "hand_off",
    content: "Write a summary",
    createdAtUnixMs: 3,
    runId: "r2",
    attachments: [],
    recalled: [],
  };
  const open = async () => {
    fireEvent.keyDown(await screen.findByRole("button", { name: "More actions" }), {
      key: "Enter",
    });
    fireEvent.click(await screen.findByRole("menuitem", { name: "Go on in another conversation" }));
    return within(await screen.findByTestId("hand-off"));
  };

  it("shows the summary of the agent, which can be changed before it goes", async () => {
    const answer = { ...asked, role: "assistant", content: "Dates are done." };
    const written = session({ messages: [...session().messages, asked, answer] });
    agentSession.writeHandOff.mockResolvedValue(written);
    agentSession.continueElsewhere.mockResolvedValue(session({ id: "s2" }));
    show(<Conversation projectId="p" sessionId="s1" />);
    const dialog = await open();
    expect(agentSession.writeHandOff).toHaveBeenCalledTimes(1);
    const box = await dialog.findByRole("textbox", { name: "Summary that goes along" });
    await waitFor(() => expect(box).toHaveValue("Dates are done."));
    fireEvent.change(box, { target: { value: "Dates are done. Texts are left." } });
    fireEvent.click(dialog.getByRole("button", { name: "Begin" }));
    await waitFor(() =>
      expect(agentSession.continueElsewhere).toHaveBeenCalledWith("p", "s1", {
        title: "Going on: Swap the date library",
        content: expect.stringMatching(/summary:\n\nDates are done. Texts are left.$/),
        agent: { providerSlug: "codex", permission: "approval_required" },
      }),
    );
    await waitFor(() =>
      expect(navigate).toHaveBeenCalledWith({
        to: "/sessions/$sessionId",
        params: { sessionId: "s2" },
      }),
    );
  });

  it("lets the person write when the agent did not", async () => {
    agentSession.getAgentSession.mockResolvedValue(
      session({ status: "failed", messages: [...session().messages, asked] }),
    );
    agentSession.writeHandOff.mockRejectedValue(new Error("offline"));
    show(<Conversation projectId="p" sessionId="s1" />);
    const dialog = await open();
    expect(await dialog.findByText(/There is no summary from Codex/)).toBeInTheDocument();
    expect(dialog.getByRole("button", { name: "Begin" })).toBeDisabled();
    fireEvent.change(dialog.getByRole("textbox"), { target: { value: "By hand" } });
    expect(dialog.getByRole("button", { name: "Begin" })).toBeEnabled();
  });
});

describe("Attachments", () => {
  const picture = { type: "image", name: "screen.png", data: "data:image/png;base64,AA==" };
  const pick = (name: string) =>
    fireEvent.change(screen.getByTestId("attach-files"), {
      target: { files: [new File(["x"], name)] },
    });
  const sent = () => agentSession.sendAgentSessionMessage.mock.calls[0]?.[2];

  it("mentions a file with the keyboard, and lets it go when its name leaves the text", async () => {
    agentSession.sendAgentSessionMessage.mockResolvedValue(session());
    projectFiles.findProjectFiles.mockResolvedValue([
      { name: "filters", relativePath: "src/filters", isDirectory: true },
      { name: "Filters.tsx", relativePath: "src/Filters.tsx", isDirectory: false },
    ]);
    show(<Conversation projectId="p" sessionId="s1" />);
    const box = await screen.findByTestId<HTMLTextAreaElement>("sessions-composer");
    fireEvent.change(box, { target: { value: "See @filt" } });
    const menu = within(await screen.findByTestId("mention-menu"));
    expect(menu.getAllByRole("option")).toHaveLength(2);
    expect(projectFiles.findProjectFiles).toHaveBeenLastCalledWith("p", "filt", "s1");
    fireEvent.keyDown(box, { key: "ArrowDown" });
    fireEvent.keyDown(box, { key: "Enter" });
    await waitFor(() => expect(box).toHaveValue("See @Filters.tsx "));
    expect(screen.queryByTestId("mention-menu")).toBeNull();
    await waitFor(() => expect(screen.getByRole("button", { name: "Send" })).toBeEnabled());
    fireEvent.keyDown(box, { key: "Enter" });
    const file = { type: "file", path: "src/Filters.tsx", lines: null };
    await waitFor(() =>
      expect(sent()).toEqual({ content: "See @Filters.tsx", attachments: [file] }),
    );
  });

  it("asks before a file that may have a secret goes", async () => {
    agentSession.sendAgentSessionMessage.mockResolvedValue(session());
    const file = { type: "text", name: ".env.local", terminal: false, text: "KEY=1" };
    attachedFiles.read.mockResolvedValue(file);
    projectFiles.namesWithSecrets.mockResolvedValue([".env.local"]);
    show(<Conversation projectId="p" sessionId="s1" />);
    const box = await screen.findByTestId("sessions-composer");
    fireEvent.change(box, { target: { value: "Look" } });
    pick(".env.local");
    expect(await screen.findByText(".env.local may have a secret")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: "Attach anyway" }));
    expect(screen.getByTestId("draft-attachments")).toHaveTextContent(".env.local1 line");
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    await waitFor(() => expect(sent()).toEqual({ content: "Look", attachments: [file] }));
  });

  it("says what cannot go, and which CLI does not see pictures", async () => {
    show(<Conversation projectId="p" sessionId="s1" />);
    await screen.findByTestId("sessions-composer");
    attachedFiles.read.mockResolvedValueOnce(null);
    pick("video.mp4");
    expect(await screen.findByText("video.mp4 cannot be attached")).toBeInTheDocument();
    attachedFiles.read.mockResolvedValueOnce(picture);
    pick("screen.png");
    expect(await screen.findByText("Codex takes no images here")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Take screen.png out" }));
    expect(screen.queryByText("Codex takes no images here")).toBeNull();
  });

  it("takes pieces from the rest of the screen", async () => {
    show(<Conversation projectId="p" sessionId="s1" />);
    await screen.findByTestId("sessions-composer");
    const piece = { type: "text", name: "", terminal: true, text: "a\nb" } as const;
    act(() => useMessageInboxStore.getState().put(piece));
    expect(await screen.findByTestId("draft-attachments")).toHaveTextContent("Terminal2 lines");
  });

  it("shows what went with a message", async () => {
    agentSession.readImage.mockResolvedValue(picture.data);
    const [question, answer] = session().messages as [AgentSessionMessage, AgentSessionMessage];
    const attachments: MessageAttachment[] = [
      { type: "image", id: "i", name: "screen.png" },
      { type: "file", path: "src/a.ts", lines: [10, 32] },
    ];
    agentSession.getAgentSession.mockResolvedValue(
      session({ messages: [{ ...question, attachments }, answer] }),
    );
    show(<Conversation projectId="p" sessionId="s1" />);
    const own = within(await screen.findByTestId("sent-attachments"));
    expect(own.getByText("lines 10 to 32")).toBeInTheDocument();
    expect(await own.findByRole("img", { name: "screen.png" })).toBeInTheDocument();
  });
});

describe("Context window", () => {
  const filled = (usedTokens: number) => ({
    run: run(),
    usage,
    context: { beganTokens: 38_000, usedTokens, sizeTokens: 258_000 },
    model: "gpt-codex",
    actions: 0,
    changedFiles: 0,
    failure: null,
  });

  it("says how full it is and what takes it", async () => {
    agentSession.listRuns.mockResolvedValue([filled(142_000)]);
    show(<Conversation projectId="p" sessionId="s1" />);
    const meter = await screen.findByRole("button", { name: "Context window: 55% full" });
    expect(screen.queryByTestId("context-notice")).toBeNull();
    fireEvent.click(meter);
    const breakdown = within(await screen.findByTestId("context-breakdown"));
    const rows = breakdown.getAllByRole("listitem").map((row) => row.textContent);
    expect(rows).toEqual(["Which screens use it?104K", "Beginning: rules, tools, and MCP38K"]);
    // This CLI does not know how to.
    expect(breakdown.queryByRole("button", { name: "Sum up now" })).toBeNull();
  });

  it("warns once when it is nearly full, and sums the conversation up", async () => {
    agentSession.getAgentSession.mockResolvedValue(session({ canSumUp: true }));
    agentSession.sumUpAgentSession.mockResolvedValue(session({ canSumUp: true }));
    agentSession.listRuns.mockResolvedValue([filled(227_000)]);
    show(<Conversation projectId="p" sessionId="s1" />);
    const notice = within(await screen.findByTestId("context-notice"));
    fireEvent.click(notice.getByRole("button", { name: "Sum up now" }));
    await waitFor(() => expect(agentSession.sumUpAgentSession).toHaveBeenCalledWith("p", "s1"));
    fireEvent.click(notice.getByRole("button", { name: "Close" }));
    expect(screen.queryByTestId("context-notice")).toBeNull();
    expect(screen.getByTestId("context-meter")).toBeInTheDocument();
  });
});

describe("What a conversation learned", () => {
  const learned = (id: string, text: string, ownerId = "s1"): MemoryProposal => ({
    id,
    kind: "fact",
    text,
    origin: { ownerKind: "conversation", ownerId, title: "" },
    replaces: null,
    createdAtUnixMs: 1,
  });

  it("is kept when the person picks it, and only then", async () => {
    knowledge.listProposals.mockResolvedValue([
      learned("a", "One"),
      learned("b", "Two"),
      learned("c", "Of another", "s2"),
    ]);
    show(<Conversation projectId="p" sessionId="s1" />);
    const notice = within(await screen.findByTestId("sessions-learned"));
    expect(notice.queryByText("Of another")).not.toBeInTheDocument();
    fireEvent.click(notice.getByRole("checkbox", { name: "Keep “Two”" }));
    fireEvent.click(notice.getByRole("button", { name: "Keep 1" }));
    await waitFor(() => expect(knowledge.keepProposal).toHaveBeenCalledWith("p", "a"));
    expect(knowledge.keepProposal).toHaveBeenCalledTimes(1);
    fireEvent.click(await notice.findByRole("button", { name: "Not now" }));
    expect(screen.queryByTestId("sessions-learned")).not.toBeInTheDocument();
  });

  it("is asked for by the person too", async () => {
    knowledge.listProposals.mockResolvedValue([]);
    agentSession.learn.mockResolvedValue(session());
    show(<Conversation projectId="p" sessionId="s1" />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Keep something of this conversation" }),
    );
    await waitFor(() => expect(agentSession.learn).toHaveBeenCalledWith("p", "s1"));
  });
});

describe("Conversation in a copy", () => {
  it("brings the changes to the project after a confirmation", async () => {
    agentSession.getAgentSession.mockResolvedValue(session({ copyBranch: "chat/dates-1a2b3c" }));
    agentSession.getCopyChanges.mockResolvedValue({
      files: [{ path: "a.ts", kind: "changed", added: 1, removed: 0, lines: "+a" }],
      commits: 2,
      isMerging: false,
    });
    agentSession.closeCopy.mockResolvedValue(undefined);
    const nothingDecided = { asked: [], proposals: [], choices: [] };
    copyMerge.read.mockResolvedValue({ alone: [], conflicts: [], work: nothingDecided });
    show(<Conversation projectId="p" sessionId="s1" />);
    expect(
      await screen.findByText("Separate copy · 1 file changed · 2 commits"),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Bring to the project" }));
    expect(agentSession.closeCopy).not.toHaveBeenCalled();
    const dialog = within(await screen.findByRole("dialog"));
    fireEvent.click(dialog.getByRole("button", { name: "Bring to the project" }));
    await waitFor(() => expect(agentSession.closeCopy).toHaveBeenCalledWith("s1", true));
  });

  it("lets the person decide what both sides changed", async () => {
    agentSession.getAgentSession.mockResolvedValue(session({ copyBranch: "chat/dates-1a2b3c" }));
    const file = { path: "src/a.ts", kind: "modified", added: 1, removed: 1, lines: [] };
    const changes = { files: [file, { ...file, path: "src/b.ts" }], commits: 0, isMerging: false };
    agentSession.getCopyChanges.mockResolvedValue(changes);
    agentSession.closeCopy.mockResolvedValue(undefined);
    const lines = { above: "one\n", below: "three\n", before: "two\n", line: 2 };
    const conflict = { id: "c1", project: "TWO\n", conversation: "2\n", ...lines };
    const asked = { asked: ["c1"], choices: [] };
    const proposal = { id: "c1", answer: { type: "text", text: "Two\n" }, why: "Fits both" };
    copyMerge.read.mockResolvedValue({
      alone: [{ ...file, path: "src/b.ts" }],
      conflicts: [{ path: "src/a.ts", lines: [conflict], whole: null }],
      work: { ...asked, proposals: [proposal] },
    });
    copyMerge.choose.mockImplementation((_: string, choices: unknown[]) =>
      Promise.resolve({ ...asked, proposals: [proposal], choices }),
    );
    show(<Conversation projectId="p" sessionId="s1" />);
    await screen.findByText("Separate copy · 2 files changed");
    fireEvent.click(screen.getByRole("button", { name: "Bring to the project" }));
    const dialog = within(await screen.findByRole("dialog"));
    expect(dialog.getByText("1 file changed on both sides")).toBeInTheDocument();
    fireEvent.click(dialog.getByRole("radio", { name: /Decide myself/ }));
    fireEvent.click(dialog.getByRole("button", { name: "Continue" }));

    const view = within(await screen.findByTestId("copy-merge"));
    expect(copyMerge.ask).not.toHaveBeenCalled();
    const bring = view.getByRole("button", { name: "Bring to the project" });
    expect(bring).toBeDisabled();
    expect(view.getByText("Fits both")).toBeInTheDocument();
    fireEvent.click(view.getByRole("button", { name: "Accept" }));
    await waitFor(() => expect(bring).toBeEnabled());
    fireEvent.click(view.getByRole("button", { name: "Undo" }));
    await waitFor(() => expect(bring).toBeDisabled());
    const project = within(view.getByRole("region", { name: "In the project" }));
    fireEvent.click(project.getByRole("button", { name: "Use this one" }));
    const answer = { type: "project" };
    await waitFor(() =>
      expect(copyMerge.choose).toHaveBeenLastCalledWith("s1", [{ id: "c1", answer }]),
    );
    await waitFor(() => expect(bring).toBeEnabled());
    fireEvent.click(bring);
    await waitFor(() => expect(agentSession.closeCopy).toHaveBeenCalledWith("s1", true));
  });

  it("only warns when a conversation shares the folder", async () => {
    agentRun.listWorkingAgents.mockResolvedValue([other, { ...other, conversationId: "s1" }]);
    show(<Conversation projectId="p" sessionId="s1" />);
    expect(await screen.findByText("Codex already works in this folder")).toBeInTheDocument();
    expect(screen.queryByRole("radio")).not.toBeInTheDocument();
    expect(screen.queryByTestId("sessions-copy")).not.toBeInTheDocument();
  });
});

describe("NewConversation", () => {
  it("names the conversation after its first message", async () => {
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockResolvedValue(session({ id: "new" }));
    show(<NewConversation projectId="p" projectName="demo" />);
    await screen.findByRole("button", { name: /Claude Code/ });
    fireEvent.change(screen.getByTestId("sessions-composer"), {
      target: { value: "Swap the date library\nand run the tests" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    const agent = { providerSlug: "claude_code", permission: "approval_required" };
    expect(agentSession.createAgentSession).toHaveBeenCalledWith(
      "p",
      "Swap the date library",
      agent,
      false,
    );
    expect(navigate.mock.calls[0]?.[0]).toMatchObject({ params: { sessionId: "new" } });
  });

  it("offers a copy only when another agent works in the folder of the project", async () => {
    agentRun.listWorkingAgents.mockResolvedValue([
      { ...other, projectId: "elsewhere" },
      { ...other, inProjectFolder: false },
      other,
    ]);
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockResolvedValue(session({ id: "new" }));
    show(<NewConversation projectId="p" projectName="demo" />);
    expect(await screen.findByText("Codex already works in this folder")).toBeInTheDocument();
    expect(screen.getByRole("radio", { name: /separate copy/ })).toBeChecked();
    fireEvent.change(screen.getByTestId("sessions-composer"), { target: { value: "Hello" } });
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(agentSession.createAgentSession.mock.calls[0]?.[3]).toBe(true);
  });

  it("asks for the command that prepares the copy before the conversation begins", async () => {
    projectAction.list.mockResolvedValueOnce([install]);
    agentRun.listWorkingAgents.mockResolvedValue([other]);
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockResolvedValue(session({ id: "new" }));
    show(<NewConversation projectId="p" projectName="demo" />);
    await screen.findByText("Codex already works in this folder");
    fireEvent.change(screen.getByTestId("sessions-composer"), { target: { value: "Hello" } });
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    expect(await screen.findByText("pnpm install")).toBeInTheDocument();
    expect(agentSession.createAgentSession).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Trust and run" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(project.trustCommand).toHaveBeenCalledWith("p", "pnpm install");
  });

  it("works in the project when the person wants it", async () => {
    agentRun.listWorkingAgents.mockResolvedValue([other]);
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockResolvedValue(session({ id: "new" }));
    show(<NewConversation projectId="p" projectName="demo" />);
    fireEvent.click(await screen.findByRole("radio", { name: /folder of the project/ }));
    fireEvent.change(screen.getByTestId("sessions-composer"), { target: { value: "Hello" } });
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(agentSession.createAgentSession.mock.calls[0]?.[3]).toBe(false);
  });

  it("begins as the settings say", async () => {
    defaults({ provider: "codex", permission: "read_only" });
    show(<NewConversation projectId="p" projectName="demo" />);
    expect(await screen.findByRole("button", { name: /Codex/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Read only/ })).toBeInTheDocument();
  });

  it.each([
    ["always", true],
    ["never", false],
  ] as const)("does not ask about the copy when the settings say %s", async (choice, copies) => {
    defaults({ separateCopy: choice });
    agentRun.listWorkingAgents.mockResolvedValue([other]);
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockResolvedValue(session({ id: "new" }));
    show(<NewConversation projectId="p" projectName="demo" />);
    await screen.findByRole("button", { name: /Claude Code/ });
    await waitFor(() => expect(agentRun.listWorkingAgents).toHaveBeenCalled());
    fireEvent.change(screen.getByTestId("sessions-composer"), { target: { value: "Hello" } });
    await waitFor(() => expect(screen.getByRole("button", { name: "Start" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    await waitFor(() => expect(navigate).toHaveBeenCalled());
    expect(screen.queryByTestId("sessions-shared-folder")).toBeNull();
    expect(agentSession.createAgentSession.mock.calls[0]?.[3]).toBe(copies);
  });

  it("keeps the message and no empty conversation when the agent does not begin", async () => {
    agentSession.createAgentSession.mockResolvedValue(session({ id: "new" }));
    agentSession.sendAgentSessionMessage.mockRejectedValue(new Error("no"));
    agentSession.deleteAgentSession.mockResolvedValue(undefined);
    show(<NewConversation projectId="p" projectName="demo" />);
    await screen.findByRole("button", { name: /Claude Code/ });
    const box = screen.getByTestId("sessions-composer");
    fireEvent.change(box, { target: { value: "Hello" } });
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
    await waitFor(() => expect(agentSession.deleteAgentSession).toHaveBeenCalledWith("p", "new"));
    expect(box).toHaveValue("Hello");
    expect(navigate).not.toHaveBeenCalled();
  });
});
