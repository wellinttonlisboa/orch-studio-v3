import { render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { BoardCard } from "@/domain/board/card";
import { KanbanCard } from "@/presentation/components/kanban-card";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

const sampleCard: BoardCard = {
  id: "card-1",
  title: "Ship Kanban v2",
  description: "",
  status: "with_agent",
  cardType: "feature",
  cardSize: "medium",
  phase: "specify",
  activePhases: ["specify", "analysis"],
  sprintId: null,
  specDir: ".orch-v3/specs/card-1",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "agent",
  needsYouReason: null,
  journeySteps: [
    { step: "refinement", status: "active" },
    { step: "analysis", status: "pending" },
  ],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
};

function renderKanban(ui: ReactElement) {
  return render(<PresentationMotionProvider>{ui}</PresentationMotionProvider>);
}

describe("KanbanCard", () => {
  it("renders card metadata and test id", () => {
    renderKanban(<KanbanCard card={sampleCard} onOpen={vi.fn()} />);
    expect(screen.getByTestId("journey-step-bar")).toBeInTheDocument();
    expect(screen.getByTestId("kanban-card")).toBeInTheDocument();
    expect(screen.getByText("Ship Kanban v2")).toBeInTheDocument();
    expect(screen.getByText("card-1")).toBeInTheDocument();
    expect(screen.queryByText(/\$[\d,.]+/)).not.toBeInTheDocument();
  });
});
