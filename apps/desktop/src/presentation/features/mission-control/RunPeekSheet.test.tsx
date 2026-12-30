import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentRunEvent, AgentRunOutput, AgentRunSnapshot } from "@/domain/agentRun/agentRun";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import type { Project } from "@/domain/project/project";
import { RunPeekSheet } from "@/presentation/features/mission-control/RunPeekSheet";
import { useUiStore } from "@/stores/uiStore";

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/there">{children}</a>,
  useNavigate: () => vi.fn(),
}));

const shop: Project = {
  id: "shop",
  displayName: "Shop",
  path: "/code/shop",
  favorite: false,
  stackTags: [],
  healthStatus: "ready",
  icon: null,
  archivedAtUnixMs: null,
};

const run = (own: Partial<AgentRunSnapshot> = {}): AgentRunSnapshot => ({
  id: "run-1",
  cardId: null,
  stage: null,
  providerSlug: "claude_code",
  status: "running",
  takesAnswers: true,
  waitsForPerson: false,
  startedAtUnixMs: Date.now() - 1_000,
  finishedAtUnixMs: null,
  ...own,
});

const output = (own: Partial<AgentRunOutput> = {}): AgentRunOutput => ({
  run: run(),
  items: [
    {
      id: "m1",
      parentId: null,
      kind: { type: "message", text: "Done." },
      state: "completed",
      output: "",
      request: null,
      startedAtUnixMs: Date.now(),
      finishedAtUnixMs: Date.now(),
    },
  ],
  usage: {
    inputTokens: 1,
    cachedInputTokens: null,
    outputTokens: 1,
    reasoningTokens: null,
    costUsd: null,
    coverage: "partial",
  },
  context: null,
  limit: null,
  model: "default",
  raw: "",
  failure: null,
  ...own,
});

const working = (own: Partial<WorkingAgent> = {}): WorkingAgent => ({
  run: run(),
  conversationId: "talk",
  projectId: "shop",
  projectName: "Shop",
  title: "Explain the payments flow",
  inProjectFolder: false,
  doing: null,
  ...own,
});

const session = (): AgentSession => ({
  id: "talk",
  projectId: "shop",
  title: "Explain the payments flow",
  providerSlug: "claude_code",
  permission: "approval_required",
  copyBranch: "code/talk",
  canSumUp: false,
  queue: [],
  status: "working",
  messages: [],
  run: run(),
  createdAtUnixMs: 1,
  updatedAtUnixMs: 2,
});

let agents: WorkingAgent[] = [];
let live = output();
let tell: ((event: AgentRunEvent) => void) | undefined;

const gateways = {
  project: {
    kind: "http",
    listProjects: async () => [shop],
  },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({
      agents: [
        {
          kind: "claude_code",
          displayName: "Claude Code",
          executablePath: "/bin/claude",
          version: "1.0",
          installed: true,
        },
      ],
    }),
    subscribeAgentsChanged: () => () => {},
  },
  agentRun: {
    kind: "http",
    listWorkingAgents: async () => agents,
    subscribeActivity: () => () => {},
    getRunOutput: async () => live,
    subscribeRunEvents: (
      _projectId: string,
      _runId: string,
      onEvent: (event: AgentRunEvent) => void,
    ) => {
      tell = onEvent;
      return () => {
        tell = undefined;
      };
    },
    stopRun: async () => {},
  },
  agentSession: {
    kind: "http",
    getAgentSession: async () => session(),
    sendAgentSessionMessage: async () => session(),
    stopAgentSession: async () => {},
  },
  approvals: {
    kind: "http",
    listApprovals: async () => [],
    decideApproval: async () => {},
  },
};

vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <RunPeekSheet
        peek={{
          projectId: "shop",
          runId: "run-1",
          title: "",
          conversationId: "talk",
        }}
        onClose={() => {}}
      />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  agents = [working()];
  live = output();
  tell = undefined;
  useUiStore.setState({ activeProjectId: "shop" });
});

it("shows Running while the run is going", async () => {
  show();
  expect(await screen.findByText("Done.")).toBeVisible();
  expect(screen.getByTestId("peek-status")).toHaveTextContent(/Running/);
  expect(screen.getByText("Live")).toBeVisible();
});

it("shows Finished when the run ends, even if the log already says Done", async () => {
  show();
  expect(await screen.findByTestId("peek-status")).toHaveTextContent(/Running/);
  agents = [];
  live = output({
    run: run({ status: "completed", finishedAtUnixMs: Date.now() }),
  });
  await act(async () => {
    tell?.({ kind: "status_changed", status: "completed" });
    tell?.({ kind: "completed" });
  });
  await waitFor(() => expect(screen.getByTestId("peek-status")).toHaveTextContent("Finished"));
  expect(screen.queryByText("Live")).not.toBeInTheDocument();
});
