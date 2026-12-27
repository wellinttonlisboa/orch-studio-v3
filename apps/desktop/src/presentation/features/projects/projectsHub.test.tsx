import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import { filterProjectHub } from "@/domain/project/projectHubFilter";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { ProjectsHub } from "@/presentation/features/projects/ProjectsHub";

const mutateAsyncClone = vi.fn();
const hubState = vi.hoisted(() => ({
  entries: [] as ProjectHubEntry[],
}));

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    project: { kind: "http", pickProjectDirectory: vi.fn(), analyzeProject: vi.fn() },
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

describe("filterProjectHub", () => {
  it("filters 1200 synthetic hub entries quickly", () => {
    const entries = Array.from({ length: 1200 }, (_, i) => makeHubEntry(i));
    const start = performance.now();
    const initialized = filterProjectHub(entries, { search: "", filterId: "initialized" });
    const needsAttention = filterProjectHub(entries, {
      search: "",
      filterId: "needs_attention",
    });
    const elapsed = performance.now() - start;
    expect(elapsed).toBeLessThan(500);
    expect(initialized.length).toBe(entries.filter((e) => e.layout.initialized).length);
    expect(needsAttention.length).toBe(entries.filter((e) => e.needsAttention).length);
  });
});

describe("ProjectsHub virtualization", () => {
  beforeAll(() => {
    global.ResizeObserver = class {
      observe() {}
      unobserve() {}
      disconnect() {}
    } as typeof ResizeObserver;
  });

  it("reports filtered totals in the window marker", () => {
    hubState.entries = Array.from({ length: 120 }, (_, i) => makeHubEntry(i));
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={client}>
        <ProjectsHub activeProjectId={null} onOpenClone={vi.fn()} onOpenRegister={vi.fn()} />
      </QueryClientProvider>,
    );
    expect(screen.getByTestId("catalog-window-count").textContent).toBe("120");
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
