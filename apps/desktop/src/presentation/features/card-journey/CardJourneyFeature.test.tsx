import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { BoardCard } from "@/domain/board/card";
import { CardJourneyFeature } from "@/presentation/features/card-journey/CardJourneyFeature";

const card: BoardCard = {
  id: "c1",
  title: "Journey card",
  description: "",
  cardType: "feature",
  cardSize: "small",
  stage: "specify",
  activeStages: ["specify", "tasks"],
  sprintId: null,
  specDir: ".code/specs/c1",
  approvedGates: ["spec"],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "waiting",
  needsYouReason: null,
  stages: [{ stage: "specify", progress: "active" }],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
};

vi.mock("@/application/gateways", () => ({
  useGateways: () => ({
    board: { kind: "test" },
    cardOrchestration: {
      kind: "test",
      reconcileCard: vi.fn(),
      approveGate: vi.fn(),
      getLiveRun: vi.fn().mockResolvedValue(null),
      listRuns: vi.fn().mockResolvedValue([]),
    },
    flow: { kind: "test", listQuestions: vi.fn().mockResolvedValue([]) },
    sessionDurable: {
      kind: "test",
      listCheckpoints: vi.fn().mockResolvedValue([]),
      createCheckpoint: vi.fn(),
    },
    approvals: { kind: "test" },
    project: { kind: "test", listProjects: vi.fn() },
    settings: { kind: "test", getAppSettings: vi.fn() },
  }),
}));

vi.mock("@/application/useCases/board/useCardJourney", () => ({
  useCardJourney: () => ({
    isLoading: false,
    data: {
      card,
      pendingGate: null,
      nextActivity: { kind: "test_run" },
    },
  }),
}));

vi.mock("@/application/useCases/flow/useCardAgentQuestions", () => ({
  useCardAgentQuestions: () => ({ data: [] }),
}));

const mutateTransition = vi.fn();

vi.mock("@/application/useCases/board/useTransitionCardStage", () => ({
  useTransitionCardStage: () => ({
    mutateAsync: (...args: unknown[]) => {
      mutateTransition(...args);
      return Promise.resolve(undefined);
    },
    isPending: false,
    isError: false,
  }),
}));

vi.mock("@/application/useCases/agentSession/useAgentSessions", () => ({
  useAgentSessions: () => ({
    data: [
      {
        id: "c1",
        projectId: "p1",
        title: "Journey card",
        providerSlug: "cursor",
        status: "idle",
        messages: [],
        createdAtUnixMs: 0,
        updatedAtUnixMs: 0,
      },
    ],
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardReconcile", () => ({
  useCardReconcile: () => ({
    data: {
      stage: "specify",
      activeStages: ["specify"],
      skippedStages: [],
      hasSpec: true,
      hasPlan: false,
      hasTasks: false,
      hasPrompts: false,
      pendingGate: null,
      nextActivity: { kind: "test_run" },
    },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useApproveCardGate", () => ({
  useApproveCardGate: () => ({
    mutate: vi.fn(),
    isPending: false,
  }),
}));

vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId: "p1" }),
}));

vi.mock("@/application/useCases/approvals/useApprovalsSse", () => ({
  useApprovalsSse: () => undefined,
}));

vi.mock("@/application/useCases/approvals/useListInteractiveApprovals", () => ({
  useListInteractiveApprovals: () => ({ data: [] }),
}));

vi.mock("@/application/useCases/approvals/useDecideInteractiveApproval", () => ({
  useDecideInteractiveApproval: () => ({ mutate: vi.fn(), isPending: false }),
}));

vi.mock("@/presentation/features/card-journey/CardJourneyVerificationPanel", () => ({
  CardJourneyVerificationPanel: () => <div data-testid="card-journey-verification-stub" />,
}));

vi.mock("@/application/useCases/useDetectedAgents", () => ({
  useDetectedAgents: () => ({ data: { detectedAt: "now", agents: [] } }),
}));

vi.mock("@/presentation/features/card-journey/StageRunAgent", () => ({
  StageRunAgent: () => <div data-testid="stage-run-agent-stub" />,
}));

const startRun = vi.fn();

vi.mock("@/application/useCases/cardOrchestration/useStartCardRun", () => ({
  useStartCardRun: () => ({ mutate: startRun, isPending: false }),
}));

vi.mock("@/presentation/features/card-journey/CardJourneyRefineSpecSection", () => ({
  CardJourneyRefineSpecSection: () => <div data-testid="card-journey-refine-spec-stub" />,
}));

vi.mock("@/presentation/features/card-journey/CardJourneyPlanWorkbench", () => ({
  CardJourneyPlanWorkbench: () => <div data-testid="card-journey-plan-workbench-stub" />,
}));

vi.mock("@/application/useCases/worktree/useCardWorktreeSpec", () => ({
  useCardWorktreeSpec: () => ({
    data: {
      cardId: "c1",
      baseRemote: "origin",
      baseBranch: "main",
      baseSha: "",
      branchName: "feat/c1",
      worktreePath: ".code/worktrees/c1",
      materialized: false,
      baseFromPolicy: true,
    },
  }),
}));

vi.mock("@/application/useCases/worktree/useWorktreeDrift", () => ({
  useWorktreeDrift: () => ({ data: null }),
}));

vi.mock("@/application/useCases/worktree/usePlanAssistedExit", () => ({
  usePlanAssistedExit: () => ({
    data: {
      ready: false,
      targetBaseBranch: "main",
      featureBranch: "feat/c1",
      blockers: [],
      cleanWorkingTree: true,
      driftBehind: 0,
    },
  }),
}));

vi.mock("@/application/useCases/worktree/useExecuteAssistedExit", () => ({
  useExecuteAssistedExit: () => ({ mutateAsync: vi.fn(), isPending: false, data: undefined }),
}));

vi.mock("@/application/useCases/worktree/useChangeCardBaseBranch", () => ({
  useChangeCardBaseBranch: () => ({ mutateAsync: vi.fn(), isPending: false }),
}));

vi.mock("@/application/useCases/worktree/usePreviewChangeCardBaseBranch", () => ({
  usePreviewChangeCardBaseBranch: () => ({ mutate: vi.fn(), data: null }),
}));

vi.mock("@/application/useCases/worktree/useSyncWorktreeWithBase", () => ({
  useSyncWorktreeWithBase: () => ({ mutateAsync: vi.fn(), isPending: false, isSuccess: false }),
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
  Link: ({ children, ...props }: { children: ReactNode; to: string }) => (
    <a href={props.to}>{children}</a>
  ),
}));

function renderJourney() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <CardJourneyFeature projectId="p1" cardId="c1" />
    </QueryClientProvider>,
  );
}

describe("CardJourneyFeature", () => {
  it("renders journey header, stepper, gates, and tabs", () => {
    renderJourney();
    expect(screen.getByTestId("card-journey")).toBeInTheDocument();
    expect(screen.getByTestId("card-journey-stepper")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Journey card" })).toBeInTheDocument();
    expect(screen.getByTestId("card-gate-1")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Run" })).toBeInTheDocument();
    // A card begins in the place of its stage.
    expect(screen.getByTestId("card-refinement-qa")).toBeInTheDocument();
    expect(screen.getByTestId("session-durable-toolbar")).toBeInTheDocument();
  });

  it("advances to the next stage of the track", () => {
    mutateTransition.mockClear();
    renderJourney();
    const transition = screen.getAllByTestId("card-journey-transition")[0];
    expect(transition).toBeDefined();
    fireEvent.click(within(transition as HTMLElement).getByTestId("card-journey-advance"));
    expect(mutateTransition).toHaveBeenCalledWith("tasks");
  });

  it("runs the agent of the stage and shows its work", () => {
    renderJourney();
    fireEvent.click(screen.getByTestId("live-run-start"));
    expect(startRun.mock.lastCall?.[0]).toEqual({ profileSlug: null, providerSlug: null });
    act(() => startRun.mock.lastCall?.[1].onSuccess());
    expect(screen.getByTestId("run-empty")).toBeInTheDocument();
  });
});
