import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

const listProjects = vi.hoisted(() => vi.fn());
const hubState = vi.hoisted(() => ({ entries: [] as ProjectHubEntry[] }));

vi.mock("@tanstack/react-router", () => ({ useNavigate: () => vi.fn(), Link: "a" }));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    notifications: { kind: "http", listAttentionFeed: async () => [] },
    agentRun: { kind: "http", listWorkingAgents: async () => [] },
    agentProfile: {
      kind: "http",
      getStageAgents: async () => ({ defaultProvider: null, stages: [] }),
    },
    flow: { kind: "http", listQuestions: async () => [] },
    board: { kind: "http", getCardJourney: async () => ({ card: { title: "" } }) },
    cardOrchestration: { kind: "http" },
    projectAction: { kind: "http", list: async () => [] },
    agent: { kind: "http" },
    doctor: { kind: "http" },
    project: { kind: "http", listProjects, archiveProject: vi.fn() },
  }),
}));

vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({ data: { agents: [] } }),
}));

vi.mock("@/application/useCases/doctor/useDoctorReport", () => ({
  useDoctorReport: () => ({ data: null, isLoading: false, isError: false }),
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
    activateProject: { mutateAsync: vi.fn(), isPending: false },
  }),
}));

vi.mock("@/application/useCases/useRemoveProject", () => ({
  useRemoveProject: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/projects/useInitializeProject", () => ({
  useInitializeProject: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/presentation/features/bottom-panel/useBottomTerminals", () => ({
  useBottomTerminals: () => ({ open: vi.fn() }),
}));

vi.mock("@/stores/uiStore", () => ({
  useUiStore: (selector: (state: Record<string, unknown>) => unknown) =>
    selector({
      projectsViewMode: "cards",
      projectsOrder: "name",
      setProjectsViewMode: vi.fn(),
      setProjectsOrder: vi.fn(),
      setActiveProjectId: vi.fn(),
    }),
}));

vi.stubGlobal(
  "ResizeObserver",
  class {
    observe() {}
    unobserve() {}
    disconnect() {}
  },
);

const onAdd = vi.fn();

const makeProject = (index: number): Project => ({
  id: `project-${index}`,
  displayName: `Project ${index}`,
  path: `/workspaces/project-${index}`,
  favorite: false,
  stackTags: [],
  healthStatus: "ready",
  icon: null,
  archivedAtUnixMs: null,
});

function makeHubEntry(index: number): ProjectHubEntry {
  return {
    id: `project-${index}`,
    displayName: `Project ${index}`,
    path: `/workspaces/project-${index}`,
    shortPath: `~/project-${index}`,
    favorite: false,
    healthStatus: "ready",
    needsAttention: false,
    git: {
      hasGit: true,
      currentBranch: "main",
      dirtyChangeCount: 0,
      worktreeCount: 0,
      isClean: true,
      baseBranch: "main",
      defaultRemote: "origin",
      localBranches: ["main"],
      remoteBranches: [],
    },
    layout: {
      initialized: true,
      specKitDetected: false,
      hubLabel: "initialized",
      hasConstitution: false,
    },
    doctor: { level: "ok", passCount: 1, warnCount: 0, failCount: 0, totalCount: 1, worst: null },
    counts: { activeCards: 0, vaultSecretCount: 0, activeAgentSessions: 0 },
    stacks: [],
    cardsByStage: [],
  };
}

function show() {
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <TooltipProvider>
        <ProjectsHub activeProjectId={null} onAdd={onAdd} />
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

describe("ProjectsHub empty catalog", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    hubState.entries = [];
    listProjects.mockResolvedValue([]);
  });

  it("hides the count and add menu with zero projects", async () => {
    show();
    await screen.findByTestId("projects-empty-state");
    expect(screen.queryByTestId("projects-catalog-count")).toBeNull();
    expect(screen.queryByTestId("projects-add")).toBeNull();
    expect(screen.getByTestId("projects-hub-header")).toBeInTheDocument();
    expect(screen.getByTestId("projects-hub-header-icon")).toHaveClass("size-14");
    expect(screen.getByRole("heading", { level: 1, name: "Projects" })).toHaveClass("text-2xl");
    expect(screen.getByText("Your local folders and repositories, all in one place.")).toHaveClass(
      "text-muted-foreground",
    );
  });
});

describe("ProjectsHub with projects", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    hubState.entries = [makeHubEntry(0)];
    listProjects.mockResolvedValue([makeProject(0)]);
  });

  it("shows the count badge and add menu when at least one project exists", async () => {
    show();
    await screen.findByTestId("projects-catalog-count");
    expect(screen.getByTestId("projects-catalog-count")).toHaveTextContent("1");
    expect(screen.getByTestId("projects-add")).toBeInTheDocument();
    expect(screen.queryByTestId("projects-empty-state")).toBeNull();
  });
});
