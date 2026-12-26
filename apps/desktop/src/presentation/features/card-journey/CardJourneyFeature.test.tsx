import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { BoardCard } from "@/domain/board/card";
import { CardJourneyFeature } from "@/presentation/features/card-journey/CardJourneyFeature";

const card: BoardCard = {
  id: "c1",
  title: "Journey card",
  description: "",
  status: "waiting",
  cardType: "feature",
  cardSize: "small",
  phase: "specify",
  activePhases: ["specify"],
  sprintId: null,
  specDir: ".orch-v3/specs/c1",
  approvedGates: ["spec"],
  estimatedCostUsd: 0,
};

vi.mock("@/app/composition", () => ({
  useGateways: () => ({
    board: { kind: "test" },
    cardOrchestration: {
      kind: "test",
      reconcileCard: vi.fn(),
      approveGate: vi.fn(),
    },
  }),
}));

vi.mock("@/application/useCases/board/useBoard", () => ({
  useBoard: () => ({
    isLoading: false,
    data: { projectId: "p1", cards: [card] },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useCardReconcile", () => ({
  useCardReconcile: () => ({
    data: {
      phase: "specify",
      activePhases: ["specify"],
      skippedPhases: [],
      hasSpec: true,
      hasPlan: false,
      hasTasks: false,
      hasPrompts: false,
      pendingGate: "plan",
      nextActivity: { kind: "await_human_gate", gate: "plan" },
    },
  }),
}));

vi.mock("@/application/useCases/cardOrchestration/useApproveCardGate", () => ({
  useApproveCardGate: () => ({
    mutateAsync: vi.fn(),
    isPending: false,
  }),
}));

vi.mock("@/presentation/features/card-journey/LiveExecutionPanel", () => ({
  LiveExecutionPanel: () => <div data-testid="live-execution-panel-stub" />,
}));

vi.mock("@/presentation/features/card-journey/CardWorkbenchPanel", () => ({
  CardWorkbenchPanel: () => <div data-testid="card-workbench-panel-stub" />,
}));

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, ...props }: { children: ReactNode; to: string }) => (
    <a href={props.to}>{children}</a>
  ),
}));

vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, ...props }: { children: ReactNode }) => (
    <a href={(props as { to?: string }).to ?? "#"}>{children}</a>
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
  it("renders journey header, gates, and tabs", () => {
    renderJourney();
    expect(screen.getByTestId("card-journey")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Journey card" })).toBeInTheDocument();
    expect(screen.getByTestId("card-gate-1")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Live" })).toBeInTheDocument();
  });
});
