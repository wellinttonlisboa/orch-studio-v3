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
import type { ProjectStartActionVariant } from "@/presentation/features/projects/start/projectStartWays";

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

const CARD_TEST_IDS = {
  open: "card-open",
  clone: "card-clone",
  new: "card-new",
} as const;

function Harness({ variant }: { variant: ProjectStartActionVariant }) {
  const [way, setWay] = useState<"open" | "clone" | "new" | null>(null);
  const close = () => setWay(null);
  return (
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <TooltipProvider>
        <ProjectStartActionCards
          variant={variant}
          onSelect={setWay}
          testIdFor={(id) => CARD_TEST_IDS[id]}
        />
        <OpenFolderDialog open={way === "open"} onClose={close} />
        <CloneRepositoryDialog open={way === "clone"} onClose={close} />
        <PrepareFolderDialog open={way === "new"} onClose={close} />
      </TooltipProvider>
    </QueryClientProvider>
  );
}

describe.each(["row", "tile"] as const)("ProjectStartActionCards (%s)", (variant) => {
  it("renders the same three ways with shared labels", () => {
    render(<Harness variant={variant} />);
    const row = screen.getByTestId("project-start-action-cards");
    expect(row).toHaveAttribute("data-layout", variant);
    expect(screen.getByRole("button", { name: "Open folder" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Clone repository" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "New project" })).toBeInTheDocument();
  });

  it("uses identical resting surfaces on every card", () => {
    render(<Harness variant={variant} />);
    const buttons = screen.getAllByRole("button", {
      name: /^(Open folder|Clone repository|New project)$/,
    });
    for (const button of buttons) {
      expect(button).toHaveClass(
        variant === "tile" ? "bg-surface-elevated/70" : "bg-surface-elevated",
      );
      if (variant === "row") {
        expect(button).toHaveClass("min-h-[120px]", "hover:border-accent-brand/60");
      } else {
        expect(button).toHaveClass(
          "h-[72px]",
          "w-40",
          "border-border-hairline",
          "hover:border-accent-brand/60",
        );
      }
      expect(button).toHaveAttribute("data-variant", variant);
    }
  });

  it.each([
    ["card-open", "Open folder", "lucide-folder"],
    ["card-clone", "Clone repository", "lucide-git-branch"],
    ["card-new", "New project", "lucide-sparkles"],
  ] as const)(
    "opens the %s dialog matching tile label and icon",
    async (testId, dialogName, iconClass) => {
      render(<Harness variant={variant} />);
      const tile = screen.getByTestId(testId);
      expect(tile.querySelector(`svg.${iconClass}`)).toBeTruthy();
      fireEvent.click(tile);
      const dialog = await screen.findByRole("dialog", { name: dialogName });
      expect(dialog).toBeInTheDocument();
      expect(dialog.querySelector(`svg.${iconClass}`)).toBeTruthy();
      fireEvent.click(screen.getByTestId("add-project-cancel"));
    },
  );
});

describe("ProjectStartActionCards layout", () => {
  it("row variant spans full width with three columns from 900px", () => {
    render(<Harness variant="row" />);
    expect(screen.getByTestId("project-start-action-cards")).toHaveClass(
      "w-full",
      "min-[640px]:grid-cols-3",
    );
  });

  it("tile variant uses a centered equal three-column grid", () => {
    render(<Harness variant="tile" />);
    expect(screen.getByTestId("project-start-action-cards")).toHaveClass(
      "grid",
      "grid-cols-3",
      "gap-3",
    );
    const buttons = screen.getAllByRole("button", {
      name: /^(Open folder|Clone repository|New project)$/,
    });
    for (const button of buttons) {
      expect(button).toHaveClass("w-40", "h-[72px]");
    }
  });
});
