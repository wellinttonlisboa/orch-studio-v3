import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { Project } from "@/domain/project/project";
import { filterProjectCatalog } from "@/domain/project/projectCatalogFilter";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { ProjectsCatalog } from "@/presentation/features/projects/ProjectsCatalog";

const mutateAsyncClone = vi.fn();
const mutateAsyncActivate = vi.fn();
const mutateAsyncFavorite = vi.fn();
const removeMutate = vi.fn();

vi.mock("@/application/useCases/useProjectCatalogMutations", () => ({
  useProjectCatalogMutations: () => ({
    activateProject: { mutateAsync: mutateAsyncActivate, isPending: false },
    toggleProjectFavorite: { mutateAsync: mutateAsyncFavorite, isPending: false },
    cloneGitHubProject: { mutateAsync: mutateAsyncClone, isPending: false },
  }),
}));

vi.mock("@/application/useCases/useRemoveProject", () => ({
  useRemoveProject: () => ({ mutateAsync: removeMutate, isPending: false }),
}));

vi.mock("@/application/useCases/usePickProjectDirectory", () => ({
  usePickProjectDirectory: () => ({ supportsPicker: false, pickDirectory: vi.fn() }),
}));

vi.mock("@/stores/uiStore", () => ({
  useUiStore: (selector: (state: Record<string, unknown>) => unknown) =>
    selector({
      projectsViewMode: "list",
      setProjectsViewMode: vi.fn(),
      projectsPageSize: 60,
      setProjectsPageSize: vi.fn(),
    }),
}));

function makeProject(index: number): Project {
  const favorite = index % 5 === 0;
  const kind = index % 7 === 0 ? "standalone_rag" : "repository";
  return {
    id: `project-${index}`,
    displayName: `Project ${index}`,
    path: `/workspaces/project-${index}`,
    favorite,
    lastOpenedAt:
      index % 3 === 0
        ? `2025-01-${String((index % 28) + 1).padStart(2, "0")}T00:00:00Z`
        : undefined,
    stackTags: index % 2 === 0 ? ["rust", "typescript"] : ["typescript"],
    kind,
    healthStatus: index % 11 === 0 ? "needs_setup" : "ready",
  };
}

function renderCatalog(projects: Project[]) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <ProjectsCatalog
        projects={projects}
        isLoading={false}
        isError={false}
        activeProjectId={projects[0]?.id ?? null}
        onOpenClone={vi.fn()}
        onOpenStart={vi.fn()}
        onOpenStandaloneRag={vi.fn()}
        onOpenRegister={vi.fn()}
      />
    </QueryClientProvider>,
  );
}

describe("filterProjectCatalog", () => {
  it("filters 1200 synthetic projects quickly with expected counts", () => {
    const projects = Array.from({ length: 1200 }, (_, i) => makeProject(i));
    const start = performance.now();
    const favorites = filterProjectCatalog(projects, {
      search: "",
      filterId: "favorites",
      stackTag: null,
    });
    const needsSetup = filterProjectCatalog(projects, {
      search: "",
      filterId: "needs_setup",
      stackTag: null,
    });
    const rustOnly = filterProjectCatalog(projects, {
      search: "",
      filterId: "all",
      stackTag: "rust",
    });
    const elapsed = performance.now() - start;
    expect(elapsed).toBeLessThan(500);
    expect(favorites.length).toBe(240);
    expect(needsSetup.length).toBe(projects.filter((p) => p.healthStatus === "needs_setup").length);
    expect(rustOnly.length).toBe(600);
  });
});

describe("ProjectsCatalog windowing", () => {
  it("renders a bounded slice of filtered projects", () => {
    const projects = Array.from({ length: 1200 }, (_, i) => makeProject(i));
    renderCatalog(projects);
    const count = Number(screen.getByTestId("catalog-window-count").textContent);
    expect(count).toBe(60);
    expect(screen.getAllByTestId("catalog-project-row")).toHaveLength(60);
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
