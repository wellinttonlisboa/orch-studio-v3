import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

const mutateAsyncClone = vi.fn();
const { listProjects, archiveProject } = vi.hoisted(() => ({
  listProjects: vi.fn(),
  archiveProject: vi.fn(),
}));
const hubState = vi.hoisted(() => ({
  entries: [] as ProjectHubEntry[],
}));

vi.mock("@tanstack/react-router", () => ({ useNavigate: () => vi.fn() }));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    notifications: {
      kind: "http",
      listAttentionFeed: () => Promise.resolve([0, 0].map((n) => ({ projectId: `project-${n}` }))),
    },
    agentRun: {
      kind: "http",
      listWorkingAgents: () => Promise.resolve([{ projectId: "project-2" }]),
    },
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
    activateProject: { mutateAsync: vi.fn(), isPending: false },
    cloneGitHubProject: { mutateAsync: mutateAsyncClone, isPending: false },
  }),
}));

vi.mock("@/application/useCases/usePickProjectDirectory", () => ({
  usePickProjectDirectory: () => ({ supportsPicker: false, pickDirectory: vi.fn() }),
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
      projectsViewMode: "list",
      setProjectsViewMode: vi.fn(),
    }),
}));

function makeHubEntry(index: number): ProjectHubEntry {
  return {
    id: `project-${index}`,
    displayName: `Project ${index}`,
    path: `/workspaces/project-${index}`,
    shortPath: `~/project-${index}`,
    favorite: index % 5 === 0,
    kind: "repository",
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
  };
}

const makeProject = (index: number, own: Partial<Project> = {}): Project => ({
  id: `project-${index}`,
  displayName: `Project ${index}`,
  path: `/workspaces/project-${index}`,
  favorite: false,
  stackTags: [],
  kind: "repository",
  healthStatus: "ready",
  icon: null,
  archivedAtUnixMs: null,
  ...own,
});

describe("ProjectsHub", () => {
  const show = () =>
    render(
      <QueryClientProvider
        client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
      >
        <ProjectsHub activeProjectId={null} onOpenClone={vi.fn()} onOpenRegister={vi.fn()} />
      </QueryClientProvider>,
    );

  it("puts the pinned ones first, and says what matters in each", async () => {
    hubState.entries = [0, 1, 2].map(makeHubEntry);
    listProjects.mockResolvedValue([
      makeProject(0),
      makeProject(1),
      makeProject(2, { favorite: true, displayName: "Portal" }),
    ]);
    show();
    const rows = await screen.findAllByRole("article");
    expect(rows.map((row) => row.getAttribute("aria-label"))).toEqual([
      "Portal",
      "Project 0",
      "Project 1",
    ]);
    await waitFor(() => expect(rows[1]).toHaveTextContent("2 things wait for you"));
    expect(rows[0]).toHaveTextContent("1 agent working");
    expect(rows[2]).toHaveTextContent("Not prepared yet");
    fireEvent.change(screen.getByLabelText("Search projects"), { target: { value: "ject-1" } });
    expect(screen.getByTestId("projects-catalog-count")).toHaveTextContent("1");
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
});

describe("CloneGitHubDialog", () => {
  beforeAll(() => {
    global.ResizeObserver = class {
      observe() {}
      unobserve() {}
      disconnect() {}
    } as typeof ResizeObserver;
  });

  it("rejects submit when repository is empty", () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={client}>
        <CloneGitHubDialog open onClose={vi.fn()} onSuccess={vi.fn()} />
      </QueryClientProvider>,
    );
    fireEvent.change(screen.getByTestId("clone-github-repo"), { target: { value: "" } });
    fireEvent.change(screen.getByLabelText("Destination directory"), {
      target: { value: "/tmp/clone-target" },
    });
    fireEvent.click(screen.getByTestId("clone-github-submit"));
    expect(mutateAsyncClone).not.toHaveBeenCalled();
    expect(screen.getByText("Enter a GitHub repository.")).toBeInTheDocument();
  });
});
