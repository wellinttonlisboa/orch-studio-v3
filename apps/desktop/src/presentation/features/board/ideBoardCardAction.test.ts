import { describe, expect, it } from "vitest";
import type { BoardCard } from "@/domain/board/card";
import { ideBoardCardAction } from "@/presentation/features/board/ideBoardCardAction";

const card = (partial: Partial<BoardCard>): BoardCard =>
  ({
    id: "c1",
    humanId: "CARD-1",
    title: "Retry",
    description: "",
    cardSize: "medium",
    stage: "implement",
    sprintId: null,
    specDir: "",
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
  }) as BoardCard;

describe("ideBoardCardAction", () => {
  it("asks for an answer when the card needs a person", () => {
    expect(ideBoardCardAction(card({ boardColumn: "needs_you" }), false)).toBe("answer");
  });

  it("offers Commit and PR while work is running", () => {
    expect(ideBoardCardAction(card({ boardColumn: "working" }), false)).toBe("commitPr");
  });

  it("offers Merge when an open pull request is in review", () => {
    expect(ideBoardCardAction(card({ boardColumn: "in_review" }), true)).toBe("merge");
  });
});
