import { describe, expect, it } from "vitest";
import { canDropBoardCard } from "@/domain/board/boardDrop";
import type { BoardCard } from "@/domain/board/card";

const card = (partial: Partial<BoardCard>): BoardCard => ({
  id: "c1",
  humanId: "CARD-1",
  title: "Retry",
  description: "",
  cardSize: "medium",
  stage: "implement",
  sprintId: null,
  specDir: ".code/specs/c1",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "waiting",
  needsYouReason: null,
  stages: [],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: null,
  ...partial,
});

describe("canDropBoardCard", () => {
  it("lets a waiting implement card move to Working", () => {
    expect(canDropBoardCard(card({}), "working")).toBe(true);
  });

  it("does not drag a card onto Done", () => {
    expect(canDropBoardCard(card({ boardColumn: "in_review" }), "done")).toBe(false);
  });

  it("does not drag a card onto the column it already occupies", () => {
    expect(canDropBoardCard(card({ boardColumn: "waiting" }), "waiting")).toBe(false);
  });
});
