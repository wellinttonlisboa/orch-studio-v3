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
    listProjectsHub: async () => [],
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
  agentRun: { kind: "http", listWorkingAgents: async () => [] },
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
    getReport: () => new Promise(() => {}),
    getPlanLimits: vi.fn(async (): Promise<unknown[]> => []),
    getUsagePrivacySettings: async () => ({ quotaPollingEnabled: false }),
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
  gateways.usage.getPlanLimits.mockResolvedValue([]);
  told = work;
  today = 1;
  useUiStore.setState({ activeProjectId: null });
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
  const needs = await screen.findByTestId("home-needs-you");
  await within(needs).findByText("Which rounding?");
  expect(within(needs).queryByText("Already seen")).toBeNull();
  fireEvent.click(within(needs).getByRole("button", { name: "Answer" }));
  expect(navigate).toHaveBeenLastCalledWith(
    expect.objectContaining({ to: "/board/$cardId", params: { cardId: "c" } }),
  );
  const today = await screen.findByTestId("home-today");
  expect(today.textContent).toContain("Codex finished Export orders");
  expect(today.textContent).toContain("Shop · Conversation · 1 min 5 s · $0.84");
  const numbers = screen.getByTestId("home-numbers").textContent;
  expect(numbers).toContain("1 card1 more than the week before");
  expect(numbers).toContain("43 ended well, 1 failed");
  expect(numbers).toContain("2 memorieswait for your review");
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
  for (const later of ["home-numbers", "home-spend"]) {
    expect(screen.queryByTestId(later)).toBeNull();
  }
  fireEvent.click(screen.getByTestId("home-first-open"));
  await screen.findByRole("dialog", { name: "Open a folder" });
});

it("a project where nothing was done shows how to begin, and the agents", async () => {
  told = nothing;
  show();
  await screen.findByTestId("home-first-steps");
  await screen.findByTestId("agent-version-codex_cli");
  const later = ["home-numbers", "home-working", "agent-updates-notice"];
  for (const own of later) {
    expect(screen.queryByTestId(own)).toBeNull();
  }
});

it("among the work, a new version takes only a line", async () => {
  askAgentUpdate.mockResolvedValue({
    checkedAtUnixMs: 1,
    agents: [{ ...outdated, update: { state: "running", failure: null, output: [] } }],
  });
  show();
  const notice = await screen.findByTestId("agent-updates-notice");
  expect(notice.textContent).toContain("Codex has a new version.");
  expect(screen.queryByTestId("agents-zone")).toBeNull();
  expect(screen.queryByTestId("home-first-steps")).toBeNull();
  fireEvent.click(within(notice).getByRole("button", { name: "Update" }));
  await within(notice).findByText("Updating Codex.");
  expect(askAgentUpdate).toHaveBeenCalledWith("codex_cli");
});

it("greets the person by the hour, with the project that is open", async () => {
  vi.spyOn(Date.prototype, "getHours").mockReturnValue(15);
  show();
  await screen.findByRole("heading", { level: 1, name: "Good afternoon, Ana" });
  expect(screen.getByTestId("home-greeting").textContent).toContain("Shop");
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
  expect(listEndedToday).toHaveBeenLastCalledWith(15);
  fireEvent.click(await within(zone).findByRole("button", { name: "Show 3 more" }));
  await vi.waitFor(() => expect(within(zone).getAllByRole("listitem")).toHaveLength(18));
  expect(within(zone).queryByTestId("rows-end")).toBeNull();
});
