import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import type { DoctorReport } from "@/domain/doctor/doctorReport";
import { collectNeedsYouItems } from "@/domain/needsYou/collectNeedsYouItems";
import type { Project } from "@/domain/project/project";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { MissionControl } from "@/presentation/features/mission-control/MissionControl";
import { useUiStore } from "@/stores/uiStore";

const navigate = vi.fn();
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/there">{children}</a>,
  useNavigate: () => navigate,
}));

const folder: Project = {
  id: "folder",
  displayName: "Fresh folder",
  path: "/tmp/folder",
  favorite: false,
  stackTags: [],
  healthStatus: "needs_setup",
  icon: null,
  archivedAtUnixMs: null,
};

const shop: Project = {
  ...folder,
  id: "shop",
  displayName: "Shop",
  path: "/code/shop",
  healthStatus: "ready",
};

const freshChecks: DoctorCheck[] = [
  { id: "no_agent", category: "agents", severity: "fail" },
  { id: "project_git", category: "git", severity: "warn" },
  { id: "project_folder", category: "workspace", severity: "fail" },
  { id: "agents_md", category: "workspace", severity: "fail" },
];

const healthy: DoctorReport = {
  overallStatus: "healthy",
  passCount: 1,
  warnCount: 0,
  failCount: 0,
  checks: [{ id: "project_git", category: "git", severity: "pass" }],
  checkedAtEpochMs: 1,
};

let projects: Project[];
let checks: Record<string, DoctorCheck[]>;
let working: unknown[];
let queued: unknown[];
let finished: number;
let approvals: Record<string, unknown[]>;
let questions: Record<string, unknown[]>;
let attention: Record<string, unknown[]>;
let cards: Record<string, unknown[]>;
let permissions: unknown[];
let usage: unknown;
const activated: string[] = [];
const emptyUsage = {
  total: {
    inputTokens: 0,
    cachedTokens: 0,
    outputTokens: 0,
    costUsd: 0,
    savedUsd: 0,
  },
  kinds: [],
  providers: [],
  buckets: [],
  cards: [],
  conversations: [],
  stages: [],
  models: [],
  projects: [],
  gaps: [],
  pricesTakenOn: "2026-12-27",
  history: {
    permission: "not_asked",
    reading: false,
    sessions: 0,
    readAtUnixMs: null,
    accounts: [],
  },
};

const gateways = {
  project: {
    kind: "http",
    listProjects: async () => projects,
    listProjectsHub: async () =>
      projects.map((own) => ({
        id: own.id,
        displayName: own.displayName,
        path: own.path,
        shortPath: own.path,
        favorite: false,
        healthStatus: own.healthStatus,
        needsAttention: false,
        git: {
          hasGit: true,
          dirtyChangeCount: 0,
          worktreeCount: 0,
          isClean: true,
          localBranches: [],
          remoteBranches: [],
        },
        layout: {
          initialized: true,
          specKitDetected: false,
          hubLabel: "initialized",
          hasConstitution: false,
        },
        doctor: {
          level: "ok",
          passCount: 1,
          warnCount: 0,
          failCount: 0,
          totalCount: 1,
          worst: null,
        },
        counts: { activeCards: 0, vaultSecretCount: 0, activeAgentSessions: 0 },
        stacks: [],
        cardsByStage: [],
      })),
    activateProject: async (id: string) => {
      activated.push(id);
      return projects.find((own) => own.id === id);
    },
  },
  doctor: {
    kind: "http",
    runDoctor: async (projectId: string | null) => ({
      ...healthy,
      projectId: projectId ?? undefined,
      checks: (projectId && checks[projectId]) || healthy.checks,
      failCount: ((projectId && checks[projectId]) || []).filter((own) => own.severity === "fail")
        .length,
      warnCount: ((projectId && checks[projectId]) || []).filter((own) => own.severity === "warn")
        .length,
    }),
  },
  board: {
    kind: "http",
    getBoard: async (projectId: string) => ({ projectId, cards: cards[projectId] ?? [] }),
    getBoardProjection: async (projectId: string) => ({
      projectId,
      cards: cards[projectId] ?? [],
      agentWorkingCount: 0,
      agentWorkingLimit: 1,
      needsYouCount: 0,
      columnCounts: [],
    }),
  },
  flow: {
    kind: "http",
    listApprovals: async (projectId: string) => approvals[projectId] ?? [],
    listQuestions: async (projectId: string) => questions[projectId] ?? [],
  },
  notifications: {
    kind: "http",
    listAttentionFeed: async () => Object.values(attention).flat(),
    listProjectAttentionItems: async (projectId: string) => attention[projectId] ?? [],
  },
  approvals: {
    kind: "http",
    listApprovals: async () => permissions,
  },
  worktree: {
    kind: "http",
    listWorktreeRemovalAsks: async () => [],
  },
  agentRun: {
    kind: "http",
    listWorkingAgents: async () => working,
    subscribeActivity: () => () => {},
    stopRun: async () => {},
  },
  requestQueue: {
    kind: "http",
    listQueued: async () => queued,
    dispatch: async () => ({
      status: "started",
      queued: null,
      cardId: null,
      sessionId: null,
      runId: null,
    }),
    preflight: async () => ({ ready: true, code: null }),
    runNow: async () => ({
      status: "started",
      queued: null,
      cardId: null,
      sessionId: null,
      runId: null,
    }),
    cancel: async () => {},
  },
  agentProfile: {
    kind: "http",
    listProviderModelCatalog: async () => [],
  },
  overview: {
    kind: "http",
    listEndedToday: async () => ({
      total: finished,
      runs: Array.from({ length: finished }, (_, index) => ({
        run: {
          id: `done-${index}`,
          cardId: null,
          stage: null,
          providerSlug: "codex_cli",
          status: "completed",
          takesAnswers: true,
          waitsForPerson: false,
          startedAtUnixMs: 1,
          finishedAtUnixMs: 2,
        },
        usage: {
          inputTokens: 1,
          cachedInputTokens: null,
          outputTokens: 1,
          reasoningTokens: null,
          costUsd: 0,
          coverage: "complete",
        },
        context: null,
        model: null,
        actions: 0,
        changedFiles: 0,
        failure: null,
        projectId: projects[0]?.id ?? "folder",
        conversationId: "talk",
        title: `Done ${index}`,
      })),
    }),
  },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({ agents: [] }),
    subscribeAgentsChanged: () => () => {},
  },
  usage: {
    kind: "http",
    getReport: async () => usage,
    getPlanLimits: async () => [],
    getUsagePrivacySettings: async () => ({ quotaPollingEnabled: false }),
  },
  projectWorkspace: {
    kind: "http",
    listWorkspaces: async () => [],
  },
  initiative: {
    kind: "http",
    listInitiatives: async () => [],
  },
};

vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <MissionControl />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

function tabCount(name: string) {
  return screen.getByRole("tab", { name: new RegExp(`^${name}`) }).textContent ?? "";
}

beforeEach(() => {
  vi.clearAllMocks();
  projects = [folder];
  checks = { folder: freshChecks };
  working = [];
  queued = [];
  finished = 0;
  approvals = {};
  questions = {};
  attention = {};
  cards = {};
  permissions = [];
  usage = emptyUsage;
  activated.length = 0;
  useUiStore.setState({ activeProjectId: "folder" });
});

it("counts a fresh folder from the same health findings as the Inbox", async () => {
  const inbox = collectNeedsYouItems({
    cards: [],
    checks: freshChecks,
    approvals: [],
    questions: [],
    attention: [],
    permissions: [],
  });
  show();
  await waitFor(() => expect(tabCount("All")).toContain("4"), { timeout: 10_000 });
  expect(inbox).toHaveLength(4);
  expect(tabCount("Needs you")).toContain("4");
  expect(tabCount("Running")).toContain("0");
  const needs = await screen.findByTestId("mission-needs-you");
  expect(within(needs).getByText("There is no Git repository")).toBeVisible();
  expect(within(needs).getByText("The board and the configuration are missing")).toBeVisible();
  expect(within(needs).getByText("The rules for the agents are missing")).toBeVisible();
  expect(screen.queryByText(/1 project/)).toBeNull();
  const projectsZone = await screen.findByTestId("mission-projects");
  expect(await within(projectsZone).findByText("4 health issues")).toBeVisible();
  expect(within(projectsZone).queryByText("All good")).toBeNull();
  const usageZone = await screen.findByTestId("mission-usage");
  expect(await within(usageZone).findByText("Nothing was used in this period")).toBeVisible();
  expect(
    within(usageZone).getByText(
      "Start a conversation or run a card, and the consumption shows up here.",
    ),
  ).toBeVisible();
  expect(within(usageZone).queryByText("0 projects")).toBeNull();
}, 15_000);

it("sets All to running + needs you + queued + finished today", async () => {
  projects = [shop];
  checks = { shop: [] };
  working = [
    {
      projectId: "shop",
      conversationId: "talk",
      title: "Export orders",
      run: { id: "r1", cardId: null, providerSlug: "codex_cli", startedAtUnixMs: Date.now() },
    },
    {
      projectId: "shop",
      conversationId: "talk-2",
      title: "Retry backoff",
      run: { id: "r2", cardId: null, providerSlug: "codex_cli", startedAtUnixMs: Date.now() },
    },
  ];
  queued = [
    {
      id: "q1",
      projectId: "shop",
      workType: "card",
      providerSlug: "codex_cli",
      prompt: "Docs",
      queuedAtUnixMs: Date.now(),
      position: 1,
    },
  ];
  finished = 3;
  approvals = {
    shop: [
      {
        id: "ap1",
        cardId: "c1",
        scopeToken: "s",
        scopeLabel: "Refine",
        status: "pending",
        required: true,
        requestedBy: "agent",
        decidedBy: null,
        rationale: null,
      },
    ],
  };
  cards = {
    shop: [
      {
        id: "c1",
        humanId: null,
        title: "Pay",
        description: "",
        cardSize: "medium",
        stage: "specify",
        sprintId: null,
        specDir: "",
        approvedGates: [],
        estimatedCostUsd: 0,
        ownerHandle: null,
        labelIds: [],
        boardColumn: "needs_you",
        needsYouReason: null,
        stages: [],
        labels: [],
        pendingApprovalCount: 1,
        agentProfileSlug: null,
      },
    ],
  };
  show();
  await screen.findByTestId("mission-needs-you");
  await waitFor(() => expect(tabCount("All")).toContain("7"));
  expect(tabCount("Running")).toContain("2");
  expect(tabCount("Needs you")).toContain("1");
  expect(tabCount("Queued")).toContain("1");
  expect(tabCount("Finished")).toContain("3");
});

it("adds Needs you of every registered project, not only the open one", async () => {
  projects = [folder, shop];
  checks = {
    folder: freshChecks,
    shop: [{ id: "agents_md", category: "workspace", severity: "fail" }],
  };
  show();
  await waitFor(() => expect(tabCount("Needs you")).toContain("5"));
  expect(tabCount("All")).toContain("5");
});

it("uses the same outline buttons for Request and Open board", async () => {
  projects = [shop];
  checks = { shop: [] };
  useUiStore.setState({ activeProjectId: "shop" });
  show();
  const zone = await screen.findByTestId("mission-projects");
  const request = await within(zone).findByRole("button", { name: "+ Request" });
  const board = await within(zone).findByRole("button", { name: "Open board" });
  expect(request).toHaveAttribute("data-variant", "outline");
  expect(board).toHaveAttribute("data-variant", "outline");
  expect(request.className).toContain("h-7");
  expect(board.className).toContain("h-7");
  expect(request.className).toContain("px-2.5");
  expect(board.className).toContain("px-2.5");
});

it("opens the board of the project on that row", async () => {
  projects = [folder, shop];
  checks = { folder: [], shop: [] };
  useUiStore.setState({ activeProjectId: "folder" });
  show();
  const zone = await screen.findByTestId("mission-projects");
  fireEvent.click(await within(zone).findByTestId("mission-open-board-shop"));
  await waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/board" }));
  expect(useUiStore.getState().activeProjectId).toBe("shop");
  expect(activated).toContain("shop");
});

it("shows today's project cards when the header has usage", async () => {
  projects = [shop];
  checks = { shop: [] };
  usage = {
    ...emptyUsage,
    total: {
      inputTokens: 80_000,
      cachedTokens: 1_000,
      outputTokens: 500,
      costUsd: 0.17,
      savedUsd: 0,
    },
    projects: [
      {
        projectId: null,
        name: null,
        amount: {
          inputTokens: 80_000,
          cachedTokens: 1_000,
          outputTokens: 500,
          costUsd: 0.17,
          savedUsd: 0,
        },
        outsideUsd: 0.17,
      },
    ],
  };
  useUiStore.setState({ activeProjectId: "shop" });
  show();
  const usageZone = await screen.findByTestId("mission-usage");
  expect(await within(usageZone).findByText("$0.17 · 81.5k tokens")).toBeVisible();
  expect(within(usageZone).queryByText("Nothing was used in this period")).toBeNull();
  expect(within(usageZone).getByText("Shop")).toBeVisible();
  expect(within(usageZone).getByText("$0.17")).toBeVisible();
});

it("filters the page from the underline tabs", async () => {
  show();
  await screen.findByTestId("mission-needs-you");
  fireEvent.mouseDown(screen.getByRole("tab", { name: /^Running/ }));
  await waitFor(() => expect(screen.queryByTestId("mission-needs-you")).toBeNull());
  fireEvent.mouseDown(screen.getByRole("tab", { name: /^Needs you/ }));
  expect(await screen.findByTestId("mission-needs-you")).toBeVisible();
});
