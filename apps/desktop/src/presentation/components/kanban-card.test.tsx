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
  cardType: "feature",
  cardSize: "medium",
  stage: "specify",
  activeStages: ["specify", "analysis"],
  sprintId: null,
  specDir: ".orch-v3/specs/card-1",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "agent",
  needsYouReason: null,
  stages: [
    { stage: "specify", progress: "active" },
    { stage: "analysis", progress: "pending" },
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
    expect(screen.getByTestId("card-stage-bar")).toBeInTheDocument();
    expect(screen.getByTestId("kanban-card")).toBeInTheDocument();
    expect(screen.getByText("Ship Kanban v2")).toBeInTheDocument();
    expect(screen.getByText("card-1")).toBeInTheDocument();
    expect(screen.queryByText(/\$[\d,.]+/)).not.toBeInTheDocument();
  });
});
