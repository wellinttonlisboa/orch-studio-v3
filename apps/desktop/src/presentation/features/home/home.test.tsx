import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import type { AgentStanding } from "@/domain/agent/agentUpdate";
import type { EndedWork, WorkOverview } from "@/domain/overview/workOverview";
import type { Project } from "@/domain/project/project";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { HomeOverview } from "@/presentation/features/home/HomeOverview";
import { useUiStore } from "@/stores/uiStore";

const navigate = vi.fn();
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children }: { children: ReactNode }) => <a href="/there">{children}</a>,
  useNavigate: () => navigate,
}));

const run = {
  id: "r",
  cardId: null,
  stage: null,
  providerSlug: "codex_cli",
  status: "completed" as const,
  takesAnswers: true,
  waitsForPerson: false,
  startedAtUnixMs: Date.now() - 65_000,
  finishedAtUnixMs: Date.now(),
};
const work: WorkOverview = {
  personName: "Ana Lima",
  completedToday: 3,
  failedToday: 1,
  deliveredAtUnixMs: [Date.now() - 1_000],
  proposals: [{ projectId: "shop", count: 2 }],
};
const ended: EndedWork = {
  run,
  usage: {
    inputTokens: 1,
    cachedInputTokens: null,
    outputTokens: 1,
    reasoningTokens: null,
    costUsd: 0.84,
    coverage: "complete",
  },
  context: null,
  model: null,
  actions: 1,
  changedFiles: 0,
  failure: null,
  projectId: "shop",
  conversationId: "talk",
  title: "Export orders",
};
const nothing: WorkOverview = {
  personName: null,
  completedToday: 0,
  failedToday: 0,
  deliveredAtUnixMs: [],
  proposals: [],
};
let told: WorkOverview;
const outdated: AgentStanding = {
  kind: "codex_cli",
  installer: "npm",
  installed: "1.0",
  latest: "1.1",
  standing: "outdated",
  command: "npm install --global @openai/codex@latest",
  updatesHere: true,
  atWork: 0,
  update: null,
};
const listEndedToday = vi.fn(async (limit: number) => {
  const all = Array.from({ length: today }, (_, own) => ({
    ...ended,
    run: { ...run, id: `r${own}` },
  }));
  return { total: today, runs: all.slice(0, limit) };
});
let today = 1;
const askAgentUpdate = vi.fn();
let projects: Project[];
let hub: unknown[];
let doctor: {
  overallStatus: string;
  passCount: number;
  warnCount: number;
  failCount: number;
  checks: { id: string; category: string; severity: string }[];
  checkedAtEpochMs: number;
};
const item = {
  projectId: "shop",
  severity: "warning",
  targetTab: null,
  acknowledgedAtUnixMs: null,
};
const gateways = {
  overview: { kind: "http", getWorkOverview: async () => told, listEndedToday },
  project: {
    kind: "http",
    listProjects: async () => projects,
    listProjectsHub: async () => hub,
  },
  doctor: {
    kind: "http",
    runDoctor: async () => doctor,
  },
  notifications: {
    kind: "http",
    listAttentionFeed: async () => [
      {
        ...item,
        id: "q",
        cardId: "c",
        kind: "blocking_question",
        targetRoute: "/board/c",
        title: "Which rounding?",
        createdAtUnixMs: Date.now(),
      },
      {
        ...item,
        id: "seen",
        cardId: "d",
        kind: "failed_run",
        targetRoute: "/board/d",
        title: "Already seen",
        createdAtUnixMs: 1,
        acknowledgedAtUnixMs: 2,
      },
    ],
  },
  agent: {
    kind: "http",
    detectInstalledAgents: async () => ({
      agents: [{ kind: "codex_cli", displayName: "Codex", installed: true, version: "1.0" }],
    }),
    subscribeAgentsChanged: () => () => {},
    getAgentUpdates: async () => ({ checkedAtUnixMs: Date.now(), agents: [outdated] }),
    askAgentUpdate,
  },
  agentRun: {
    kind: "http",
    listWorkingAgents: async () => [],
    subscribeActivity: () => () => {},
    stopRun: async () => {},
  },
  requestQueue: {
    kind: "http",
    listQueued: async () => [],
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
  board: { kind: "http", getBoard: async () => ({ projectId: "shop", cards: [] }) },
  worktree: {
    kind: "http",
    listWorktreeRemovalAsks: async () => [],
  },
  agentSession: {
    kind: "http",
    listAgentSessions: async () => [],
  },
  projectAction: { kind: "http", list: async () => [], listProjectActions: async () => [] },
  settings: {
    kind: "http",
    getConversationDefaults: async () => ({ own: {}, inEffect: { permission: "read_only" } }),
  },
  sprint: { kind: "http", listSprints: async () => [] },
  automations: { kind: "http", listScheduledRoutines: async () => [] },
  usage: {
    kind: "http",
    getReport: vi.fn(() => new Promise(() => {})),
    getPlanLimits: vi.fn(async (): Promise<unknown[]> => []),
    getUsagePrivacySettings: async () => ({ quotaPollingEnabled: false }),
  },
};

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
  pricesTakenOn: "2026-12-30",
  history: {
    permission: "not_asked",
    reading: false,
    sessions: 0,
    readAtUnixMs: null,
    accounts: [],
  },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <TooltipProvider>
        <HomeOverview />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  gateways.usage.getReport.mockImplementation(() => new Promise(() => {}));
  gateways.usage.getPlanLimits.mockResolvedValue([]);
  told = work;
  today = 1;
  useUiStore.setState({ activeProjectId: null });
  hub = [];
  doctor = {
    overallStatus: "healthy",
    passCount: 1,
    warnCount: 0,
    failCount: 0,
    checks: [{ id: "project_git", category: "git", severity: "pass" }],
    checkedAtEpochMs: 1,
  };
  projects = [
    {
      id: "shop",
      displayName: "Shop",
      path: "/code/shop",
      favorite: false,
      stackTags: [],
      healthStatus: "ready",
      icon: null,
      archivedAtUnixMs: null,
    },
  ];
});

it("tells what waits, what was done, and goes there", async () => {
  show();
  const needs = await screen.findByTestId("home-needs-you", {}, { timeout: 5_000 });
  await within(needs).findByText("Which rounding?");
  expect(within(needs).queryByText("Already seen")).toBeNull();
  fireEvent.click(within(needs).getByRole("button", { name: "Answer" }));
  expect(navigate).toHaveBeenLastCalledWith(
    expect.objectContaining({ to: "/board/$cardId", params: { cardId: "c" } }),
  );
  const today = await screen.findByTestId("home-today");
  expect(today.textContent).toContain("Codex finished Export orders");
  expect(today.textContent).toContain("Shop · Conversation · 1 min 5 s · $0.84");
  expect(screen.queryByTestId("home-numbers")).toBeNull();
  expect(screen.queryByTestId("home-spend")).toBeNull();
  await screen.findByTestId("home-first-steps");
});

it("shows every limit of a plan, and only the plans that tell them", async () => {
  const window = { model: null, usedPercent: 38, resetsAtUnixMs: null, lengthMinutes: 300 };
  const told = { plan: "max", state: "known", checkedAtUnixMs: 1 };
  gateways.usage.getPlanLimits.mockResolvedValue([
    {
      ...told,
      provider: "codex_cli",
      windows: [
        { ...window, kind: "session" },
        { ...window, kind: "week", usedPercent: 71 },
      ],
    },
    { ...told, provider: "kiro", state: "signed_out", windows: [] },
  ]);
  show();
  const plans = await screen.findByTestId("home-plans");
  expect(within(plans).getAllByRole("listitem")).toHaveLength(1);
  expect(plans.textContent).toContain("38%");
  expect(plans.textContent).toContain("71%");
});

it("without a project shows the ways to have one", async () => {
  projects = [];
  show();
  await screen.findByTestId("home-first-project");
  await screen.findByText("Codex");
  for (const later of ["home-numbers", "home-spend", "home-usage-today"]) {
    expect(screen.queryByTestId(later)).toBeNull();
  }
  fireEvent.click(screen.getByTestId("home-first-open"));
  await screen.findByRole("dialog", { name: "Open folder" });
});

it("a project where nothing was done shows how to begin, and the agents", async () => {
  told = nothing;
  show();
  await screen.findByTestId("home-first-steps");
  await screen.findByTestId("home-plans");
  const later = ["home-numbers", "home-working", "agent-updates-notice", "home-spend"];
  for (const own of later) {
    expect(screen.queryByTestId(own)).toBeNull();
  }
});

it("shows the empty usage state when today has no consumption", async () => {
  gateways.usage.getReport.mockResolvedValue(emptyUsage);
  show();
  const usage = await screen.findByTestId("home-usage-today");
  expect(await within(usage).findByText("Nothing was used in this period")).toBeVisible();
  expect(
    within(usage).getByText(
      "Start a conversation or run a card, and the consumption shows up here.",
    ),
  ).toBeVisible();
  expect(within(usage).getByText("Last 7 days · cost")).toBeVisible();
  expect(within(usage).getByText("See usage")).toBeVisible();
  expect(within(usage).queryByText("Estimated cost")).toBeNull();
});

it("with a project open, get started stays and the old spend chart is gone", async () => {
  show();
  await screen.findByTestId("home-first-steps");
  await screen.findByTestId("home-plans");
  expect(screen.queryByTestId("home-spend")).toBeNull();
  expect(screen.queryByTestId("home-numbers")).toBeNull();
  expect(screen.queryByTestId("agent-updates-notice")).toBeNull();
});

it("greets the person by the hour, with the project that is open", async () => {
  vi.spyOn(Date.prototype, "getHours").mockReturnValue(15);
  show();
  await screen.findByRole("heading", { level: 1, name: "Good afternoon, Ana" });
  expect(screen.getByTestId("home-greeting").textContent).toContain("Shop");
});

it("the open project shows Doctor health issues, not All good", async () => {
  useUiStore.setState({ activeProjectId: "shop" });
  hub = [
    {
      id: "shop",
      displayName: "Shop",
      path: "/code/shop",
      shortPath: "/code/shop",
      favorite: false,
      healthStatus: "needs_setup",
      needsAttention: true,
      git: {
        hasGit: false,
        dirtyChangeCount: 0,
        worktreeCount: 0,
        isClean: false,
        localBranches: [],
        remoteBranches: [],
      },
      layout: {
        initialized: false,
        specKitDetected: false,
        hubLabel: "not_initialized",
        hasConstitution: false,
      },
      doctor: {
        level: "error",
        passCount: 5,
        warnCount: 1,
        failCount: 3,
        totalCount: 9,
        worst: "no_agent",
      },
      counts: { activeCards: 0, vaultSecretCount: 0, activeAgentSessions: 0 },
      stacks: [],
      cardsByStage: [],
    },
  ];
  doctor = {
    overallStatus: "unhealthy",
    passCount: 5,
    warnCount: 1,
    failCount: 3,
    checks: [
      { id: "no_agent", category: "agents", severity: "fail" },
      { id: "project_git", category: "git", severity: "warn" },
      { id: "project_folder", category: "workspace", severity: "fail" },
      { id: "agents_md", category: "workspace", severity: "fail" },
    ],
    checkedAtEpochMs: 1,
  };
  show();
  const projectsZone = await screen.findByTestId("home-projects");
  expect(await within(projectsZone).findByText("4 health issues")).toBeVisible();
  expect(within(projectsZone).queryByText("All good")).toBeNull();
});

it("without a name and without a project, only the greeting", async () => {
  vi.spyOn(Date.prototype, "getHours").mockReturnValue(2);
  told = nothing;
  projects = [];
  show();
  await screen.findByRole("heading", { level: 1, name: "Good evening" });
});

it("a busy day opens with a few rows, and brings more when asked", async () => {
  today = 18;
  show();
  const zone = await screen.findByTestId("home-today");
  expect(within(zone).getAllByRole("listitem")).toHaveLength(5);
  expect(zone.textContent).toContain("5 of 18");
  fireEvent.click(within(zone).getByRole("button", { name: "Show 10 more" }));
  await vi.waitFor(() => expect(within(zone).getAllByRole("listitem")).toHaveLength(15));
  expect(listEndedToday).toHaveBeenLastCalledWith(15, "shop");
  fireEvent.click(await within(zone).findByRole("button", { name: "Show 3 more" }));
  await vi.waitFor(() => expect(within(zone).getAllByRole("listitem")).toHaveLength(18));
  expect(within(zone).queryByTestId("rows-end")).toBeNull();
});
