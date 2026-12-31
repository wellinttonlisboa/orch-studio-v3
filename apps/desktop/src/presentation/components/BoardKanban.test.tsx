import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import { BoardKanban } from "@/presentation/components/BoardKanban";

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    board: { kind: "test" },
    cardOrchestration: { kind: "test", startRun: vi.fn() },
    worktree: {
      kind: "test",
      listCardWorktreeStatuses: vi.fn().mockResolvedValue([]),
      getWorktreeSettings: vi.fn().mockResolvedValue({ onCreate: true, copyOnWrite: false }),
      saveWorktreeSettings: vi.fn(),
      listWorktreeRemovalAsks: vi.fn().mockResolvedValue([]),
      answerWorktreeRemoval: vi.fn(),
    },
    settings: {
      kind: "test",
      getAppSettings: vi.fn().mockResolvedValue({ developerHandle: "dev" }),
    },
  }),
}));

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({
    activeProjectId: "p1",
    activeProject: { displayName: "sansys-pay" },
  }),
}));

vi.mock("@/application/useCases/board/useBoardProjection", () => ({
  useBoardProjection: () => ({
    isLoading: false,
    data: {
      projectId: "p1",
      cards: [],
      agentWorkingCount: 0,
      agentWorkingLimit: 2,
      needsYouCount: 0,
      columnCounts: [],
    },
  }),
}));

vi.mock("@/application/useCases/board/useLabelGroups", () => ({
  useLabelGroups: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/board/useCreateCard", () => ({
  useCreateCard: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/presentation/hooks/useCliName", () => ({
  useCliName: () => (slug: string) => slug,
}));

vi.mock("@/application/useCases/mergeRequest/useMergeRequests", () => ({
  useMergeRequests: () => ({ found: [], counts: null }),
}));

vi.mock("@/application/useCases/useProjectsHub", () => ({
  useProjectsHub: () => ({
    data: [
      {
        id: "p1",
        git: { localBranches: ["main"], remoteBranches: ["origin/main"], defaultRemote: "origin" },
      },
    ],
  }),
}));

vi.mock("@tanstack/react-router", () => ({
  useNavigate: () => vi.fn(),
  useSearch: () => ({}),
}));

function renderBoard() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <BoardKanban />
    </QueryClientProvider>,
  );
}

describe("BoardKanban", () => {
  it("renders toolbar controls and search", () => {
    renderBoard();
    expect(screen.getByTestId("board-kanban")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-needs_you")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-working")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-waiting")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-in_review")).toBeInTheDocument();
    expect(screen.getByTestId("board-column-done")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("board-agent-filter"));
    expect(screen.getByTestId("board-toolbar-status")).toBeInTheDocument();
    expect(screen.getByTestId("board-toolbar-stage")).toBeInTheDocument();
    expect(screen.getByTestId("board-filter-mine")).toBeInTheDocument();
    expect(screen.getByTestId("board-search")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId("board-new-card"));
    expect(screen.getByTestId("board-worktree-on-create")).toBeInTheDocument();
  });
});
