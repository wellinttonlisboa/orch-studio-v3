import { render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { BoardCard } from "@/domain/board/card";
import { KanbanCard } from "@/presentation/components/kanban-card";
import { PresentationMotionProvider } from "@/presentation/providers/PresentationMotionProvider";

const sampleCard: BoardCard = {
  id: "card-1",
  humanId: "ES-1",
  title: "Ship Kanban v2",
  description: "",
  cardSize: "medium",
  stage: "specify",
  sprintId: null,
  specDir: ".code/specs/card-1",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "working",
  needsYouReason: null,
  stages: [
    { stage: "specify", progress: "active" },
    { stage: "plan", progress: "pending" },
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
    renderKanban(
      <KanbanCard
        card={sampleCard}
        worktree={{
          cardId: "card-1",
          humanId: "ES-1",
          branch: "card/es-1-ship-kanban-v2",
          path: ".code/worktrees/card-es-1",
          exists: true,
          dirty: false,
          additions: 12,
          deletions: 3,
        }}
        onOpen={vi.fn()}
      />,
    );
    expect(screen.getByTestId("kanban-card")).toBeInTheDocument();
    expect(screen.getByText("Ship Kanban v2")).toBeInTheDocument();
    expect(screen.getByText("ES-1")).toBeInTheDocument();
    expect(screen.getByTestId("kanban-card-branch")).toHaveTextContent("card/es-1-ship-kanban-v2");
    expect(screen.getByTestId("kanban-card-diff")).toBeInTheDocument();
    expect(screen.getByText("Medium")).toBeInTheDocument();
    expect(screen.getByTestId("card-stage-bar")).toBeInTheDocument();
  });

  it("shows Clean when the worktree has no diff", () => {
    renderKanban(
      <KanbanCard
        card={sampleCard}
        worktree={{
          cardId: "card-1",
          humanId: "ES-1",
          branch: "card/es-1-ship-kanban-v2",
          path: ".code/worktrees/card-es-1",
          exists: true,
          dirty: false,
          additions: 0,
          deletions: 0,
        }}
        onOpen={vi.fn()}
      />,
    );
    expect(screen.getByTestId("kanban-card-diff")).toHaveTextContent("Clean");
  });
});
