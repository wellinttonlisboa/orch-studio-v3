import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

const { listProjects, archiveProject } = vi.hoisted(() => ({
  listProjects: vi.fn(),
  archiveProject: vi.fn(),
}));
const activate = vi.hoisted(() => vi.fn());
const initialize = vi.hoisted(() => vi.fn());
const ui = vi.hoisted(() => ({ projectsViewMode: "cards", projectsOrder: "name" }));
const hubState = vi.hoisted(() => ({
  entries: [] as ProjectHubEntry[],
}));

const waiting = (n: number, own: object) => ({
  id: `item-${n}`,
  projectId: "project-0",
  cardId: "card",
  subjectId: null,
  title: `Item ${n}`,
  createdAtUnixMs: n,
  acknowledgedAtUnixMs: null,
  ...own,
});
const answerQuestion = vi.hoisted(() => vi.fn(() => Promise.resolve({})));
const approveGate = vi.hoisted(() => vi.fn(() => Promise.resolve({})));
const navigate = vi.hoisted(() => vi.fn());

vi.mock("@tanstack/react-router", () => ({ useNavigate: () => navigate, Link: "a" }));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    notifications: {
      kind: "http",
      listAttentionFeed: async () => [
        waiting(1, { kind: "blocked_gate", subjectId: "plan" }),
        waiting(2, { kind: "blocking_question", subjectId: "q1", title: "Which one?" }),
      ],
    },
    agentRun: {
      kind: "http",
      listWorkingAgents: async () => [
        {
          projectId: "project-2",
          conversationId: "talk",
          title: "Dark theme",
          run: { id: "r", cardId: null, providerSlug: "codex", startedAtUnixMs: Date.now() },
        },
      ],
    },
    agentProfile: {
      kind: "http",
      getStageAgents: async () => ({
        defaultProvider: null,
        stages: [{ stage: "implement", agent: { providerSlug: "codex" } }],
      }),
    },
    flow: {
      kind: "http",
      listQuestions: async () => [
        {
          id: "q1",
          cardId: "card",
          prompt: "Which one?",
          choices: [
            { id: "a", label: "The first" },
            { id: "b", label: "The second" },
          ],
          blocking: true,
          status: "open",
          answer: null,
        },
      ],
      answerQuestion,
    },
    board: {
      kind: "http",
      getCardJourney: async () => ({ card: { title: "Invoice with discount" } }),
    },
    cardOrchestration: { kind: "http", approveGate },
    projectAction: { kind: "http", list: async () => [] },
    agent: { kind: "http" },
    project: {
      kind: "http",
      listProjects,
      archiveProject,
      pickProjectDirectory: vi.fn(),
      analyzeProject: vi.fn(),
    },
    doctor: { kind: "http", runDoctor: vi.fn(), rerunProjectDoctor: vi.fn() },
  }),
}));

vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({
    data: { agents: [{ kind: "codex", displayName: "Codex", installed: true }] },
  }),
}));

vi.mock("@/application/useCases/doctor/useDoctorReport", () => ({
  useDoctorReport: () => ({ data: null, isLoading: false, isError: false }),
}));

vi.mock("@/application/useCases/doctor/useRerunProjectDoctor", () => ({
  useRerunProjectDoctor: () => ({ mutateAsync: vi.fn(), isPending: false, data: null }),
}));

vi.mock("@/application/useCases/useProjectsHub", () => ({
  useProjectsHub: () => ({
    data: hubState.entries,
    isLoading: false,
    isError: false,
    isSuccess: true,
    refetch: vi.fn(),
  }),
}));

vi.mock("@/application/useCases/useProjectCatalogMutations", () => ({
  useProjectCatalogMutations: () => ({
    activateProject: { mutateAsync: activate, isPending: false },
  }),
}));

vi.mock("@/application/useCases/useRemoveProject", () => ({
  useRemoveProject: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/projects/useInitializeProject", () => ({
  useInitializeProject: () => ({ mutateAsync: initialize, isPending: false }),
}));

vi.mock("@/presentation/features/bottom-panel/useBottomTerminals", () => ({
  useBottomTerminals: () => ({ open: vi.fn() }),
}));

vi.mock("@/stores/uiStore", () => ({
  useUiStore: (selector: (state: Record<string, unknown>) => unknown) =>
    selector({
      ...ui,
      setProjectsViewMode: vi.fn(),
      setProjectsOrder: vi.fn(),
      setActiveProjectId: vi.fn(),
    }),
}));

function makeHubEntry(index: number): ProjectHubEntry {
  return {
    id: `project-${index}`,
    displayName: `Project ${index}`,
    path: `/workspaces/project-${index}`,
    shortPath: `~/project-${index}`,
    favorite: index % 5 === 0,
    healthStatus: index % 11 === 0 ? "needs_setup" : "ready",
    needsAttention: index % 11 === 0,
    git: {
      hasGit: true,
      currentBranch: "main",
      dirtyChangeCount: index % 3,
      worktreeCount: 0,
      isClean: index % 3 === 0,
      baseBranch: "main",
      defaultRemote: "origin",
      localBranches: ["main"],
      remoteBranches: [],
    },
    layout: {
      initialized: index % 2 === 0,
      specKitDetected: false,
      hubLabel: index % 2 === 0 ? "initialized" : "not_initialized",
      hasConstitution: false,
    },
    doctor: {
      level: "ok",
      passCount: 8,
      warnCount: 0,
      failCount: 0,
      totalCount: 8,
    },
    counts: { activeCards: 0, vaultSecretCount: 0, activeAgentSessions: 0 },
    stacks: index % 2 === 0 ? ["TypeScript"] : ["Rust"],
    cardsByStage: [],
  };
}

const makeProject = (index: number, own: Partial<Project> = {}): Project => ({
  id: `project-${index}`,
  displayName: `Project ${index}`,
  path: `/workspaces/project-${index}`,
  favorite: false,
  stackTags: [],
  healthStatus: "ready",
  icon: null,
  archivedAtUnixMs: null,
  ...own,
});

const onAdd = vi.fn();
const show = () =>
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <TooltipProvider>
        <ProjectsHub activeProjectId={null} onAdd={onAdd} />
      </TooltipProvider>
    </QueryClientProvider>,
  );
const cards = () => screen.queryAllByRole("article").map((own) => own.getAttribute("aria-label"));

vi.stubGlobal(
  "ResizeObserver",
  class {
    observe() {}
    unobserve() {}
    disconnect() {}
  },
);
Element.prototype.scrollIntoView = vi.fn();

beforeEach(() => {
  vi.clearAllMocks();
  ui.projectsViewMode = "cards";
  hubState.entries = [0, 1, 2].map(makeHubEntry);
  listProjects.mockResolvedValue([
    makeProject(0),
    makeProject(1),
    makeProject(2, { favorite: true, displayName: "Portal" }),
  ]);
});

describe("ProjectsHub", () => {
  it("puts the pinned ones first, and says what matters in each", async () => {
    show();
    const rows = await screen.findAllByRole("article");
    expect(cards()).toEqual(["Portal", "Project 0", "Project 1"]);
    await waitFor(() => expect(rows[1]).toHaveTextContent("2 things wait for you"));
    expect(rows[0]).toHaveTextContent("Codex is working");
    expect(rows[2]).toHaveTextContent("Not prepared yet");
  });

  it("finds by words, by situation, and by what was picked", async () => {
    show();
    const search = await screen.findByTestId("projects-catalog-search");
    fireEvent.change(search, { target: { value: "port" } });
    expect(cards()).toEqual(["Portal"]);
    expect(screen.getByTestId("projects-catalog-count")).toHaveTextContent("1 of 3");
    // The words may also mean a technology.
    fireEvent.change(search, { target: { value: "rus" } });
    fireEvent.click(await screen.findByRole("option", { name: /Rust/ }));
    expect(cards()).toEqual(["Project 1"]);
    fireEvent.click(screen.getByRole("button", { name: "Remove Rust" }));
    fireEvent.click(await screen.findByRole("button", { name: /Waiting for you/ }));
    expect(cards()).toEqual(["Project 0"]);
    fireEvent.click(screen.getByTestId("projects-filters"));
    fireEvent.click(await screen.findByRole("checkbox", { name: /With changes/ }));
    expect(cards()).toEqual([]);
    fireEvent.click(screen.getAllByRole("button", { name: "Clear filters" })[0] as HTMLElement);
  });

  it("answers what waits without leaving the page", async () => {
    show();
    fireEvent.click(await screen.findByTestId("hub-project-waiting"));
    const panel = await screen.findByTestId("project-answers");
    expect(await within(panel).findByText("Invoice with discount")).toBeInTheDocument();
    fireEvent.click(await within(panel).findByRole("radio", { name: /The second/ }));
    fireEvent.click(within(panel).getByRole("button", { name: "Answer" }));
    await waitFor(() =>
      expect(answerQuestion).toHaveBeenCalledWith("project-0", "q1", "The second"),
    );
    fireEvent.click(within(panel).getByRole("button", { name: "Approve Plan" }));
    await waitFor(() => expect(approveGate).toHaveBeenCalledWith("project-0", "card", "plan"));
  });

  it("prepares a project before it opens, or opens it as it is", async () => {
    show();
    const card = await screen.findByRole("article", { name: "Project 1" });
    fireEvent.click(within(card).getByRole("button", { name: "Prepare and open" }));
    await waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/board" }));
    expect(initialize).toHaveBeenCalledWith({ path: "/workspaces/project-1" });
    fireEvent.click(within(card).getByTestId("hub-project-open-more"));
    fireEvent.click(await screen.findByTestId("hub-project-go-git"));
    await waitFor(() => expect(navigate).toHaveBeenCalledWith({ to: "/git" }));
  });

  it("shows no filters for a project alone", async () => {
    hubState.entries = [makeHubEntry(0)];
    show();
    await screen.findByRole("article");
    expect(screen.queryByTestId("projects-catalog-search")).toBeNull();
  });

  it("brings an archived project back", async () => {
    hubState.entries = [];
    listProjects.mockResolvedValue([makeProject(3, { archivedAtUnixMs: 1_700_000_000_000 })]);
    archiveProject.mockResolvedValue(makeProject(3));
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Archived 1" }));
    fireEvent.click(screen.getByRole("button", { name: "Bring back" }));
    await waitFor(() => expect(archiveProject).toHaveBeenCalledWith("project-3", false));
  });

  it("lists the projects in a table", async () => {
    ui.projectsViewMode = "list";
    show();
    expect(await screen.findAllByTestId("catalog-project-row")).toHaveLength(3);
    expect(screen.getByRole("columnheader", { name: "Project" })).toHaveAttribute(
      "aria-sort",
      "ascending",
    );
  });
});
