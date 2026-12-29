import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { TooltipProvider } from "@/presentation/components/ui/tooltip";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { PrepareFolderDialog } from "@/presentation/features/projects/add/PrepareFolderDialog";
import { ProjectStartActionCards } from "@/presentation/features/projects/start/ProjectStartActionCards";

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    project: {
      kind: "http",
      pickProjectDirectory: vi.fn(async () => null),
      analyzeProject: vi.fn(async () => ({
        rootPath: "/code/shop",
        directoryExists: true,
        isGitRepo: true,
        gitBranch: "main",
        hasProjectFolder: false,
        hasAgentsMd: false,
        detectedStacks: [],
        detectedAgentsCount: 0,
        localBranches: [],
        remoteBranches: [],
      })),
      getNewProjectDefaults: vi.fn(async () => ({
        prepareAfterClone: true,
        createRepository: true,
      })),
    },
  }),
}));

vi.mock("@/application/useCases/useRegisterProject", () => ({
  useRegisterProject: () => ({ mutate: vi.fn(), error: null, isPending: false }),
}));

vi.mock("@/application/useCases/useProjectCatalogMutations", () => ({
  useProjectCatalogMutations: () => ({
    cloneGitHubProject: { mutate: vi.fn(), error: null, isPending: false },
  }),
}));

vi.mock("@/application/useCases/projects/useInitializeProject", () => ({
  useInitializeProject: () => ({ mutate: vi.fn(), error: null, isPending: false }),
}));

vi.mock("@/application/useCases/settings/useNewProjectDefaults", () => ({
  useNewProjectDefaults: () => ({ data: { prepareAfterClone: true, createRepository: true } }),
}));

vi.mock("@/stores/uiStore", () => ({
  useUiStore: (selector: (s: Record<string, unknown>) => unknown) =>
    selector({ setActiveProjectId: vi.fn() }),
}));

function Harness() {
  const [way, setWay] = useState<"open" | "clone" | "new" | null>(null);
  const close = () => setWay(null);
  return (
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <TooltipProvider>
        <ProjectStartActionCards onSelect={setWay} testIdFor={(id) => `card-${id}`} />
        <OpenFolderDialog open={way === "open"} onClose={close} />
        <CloneRepositoryDialog open={way === "clone"} onClose={close} />
        <PrepareFolderDialog open={way === "new"} onClose={close} />
      </TooltipProvider>
    </QueryClientProvider>
  );
}

describe("ProjectStartActionCards", () => {
  it("renders three ways with shared labels", () => {
    render(<Harness />);
    expect(screen.getByTestId("project-start-action-cards")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open folder" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Clone from GitHub" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Prepare folder" })).toBeInTheDocument();
  });

  it("uses a full-width equal three-column grid from 900px", () => {
    render(<Harness />);
    const row = screen.getByTestId("project-start-action-cards");
    expect(row).toHaveClass("w-full", "min-[900px]:grid-cols-3");
    for (const button of screen.getAllByRole("button", {
      name: /^(Open folder|Clone from GitHub|Prepare folder)$/,
    })) {
      expect(button).toHaveClass("w-full");
    }
    expect(screen.getByRole("button", { name: "Open folder" })).toHaveClass("bg-accent-muted/35");
    expect(screen.getByRole("button", { name: "Clone from GitHub" })).toHaveClass(
      "bg-surface-elevated",
    );
    expect(screen.getByRole("button", { name: "Prepare folder" })).toHaveClass(
      "bg-surface-elevated",
    );
  });

  it.each([
    ["card-open", "Open a folder"],
    ["card-clone", "Clone from GitHub"],
    ["card-new", "Prepare a folder"],
  ] as const)("opens the %s dialog", async (testId, dialogName) => {
    render(<Harness />);
    fireEvent.click(screen.getByTestId(testId));
    expect(await screen.findByRole("dialog", { name: dialogName })).toBeInTheDocument();
  });
});
