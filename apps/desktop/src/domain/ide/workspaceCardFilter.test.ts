import { describe, expect, it } from "vitest";
import type { BoardCard } from "@/domain/board/card";
import {
  cardMatchesWorkspaceFilter,
  DEFAULT_WORKSPACE_FILTER,
} from "@/domain/ide/workspaceCardFilter";

const card = (partial: Partial<BoardCard>): BoardCard => ({
  id: "c1",
  humanId: "SP-1",
  title: "Retries",
  description: "",
  cardSize: "small",
  stage: "implement",
  sprintId: null,
  specDir: "specs/c1",
  approvedGates: [],
  estimatedCostUsd: 0,
  ownerHandle: null,
  labelIds: [],
  boardColumn: "working",
  needsYouReason: null,
  stages: [],
  labels: [],
  pendingApprovalCount: 0,
  agentProfileSlug: "claude_code",
  ...partial,
});

describe("workspace card filter", () => {
  it("hides done cards by default and matches a search", () => {
    expect(
      cardMatchesWorkspaceFilter(card({ stage: "done" }), DEFAULT_WORKSPACE_FILTER, () => "Claude"),
    ).toBe(false);
    expect(
      cardMatchesWorkspaceFilter(
        card({}),
        { ...DEFAULT_WORKSPACE_FILTER, query: "retr" },
        () => null,
      ),
    ).toBe(true);
  });
});
