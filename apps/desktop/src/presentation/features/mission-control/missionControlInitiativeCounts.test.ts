import { describe, expect, it } from "vitest";
import type { Initiative } from "@/domain/initiative/initiative";
import {
  initiativeCardIds,
  initiativeRunIds,
  needsInitiativeCount,
  needsYouCardId,
  runningInitiativeCount,
} from "@/presentation/features/mission-control/missionControlInitiativeCounts";

function initiative(partial: Partial<Initiative>): Initiative {
  return {
    id: "INIT-1",
    title: "Pix",
    workspaceId: "sansys",
    projectIds: ["shared", "pay"],
    prompt: "Add Pix",
    status: "running",
    contracts: [],
    checks: [],
    children: [
      {
        projectId: "shared",
        cardId: "card-1",
        title: "Publish",
        wave: 1,
        producer: true,
        dependsOn: [],
        status: "done",
        worktreePath: "/tmp/shared",
        branch: "initiative/shared",
        runId: "run-1",
      },
      {
        projectId: "pay",
        cardId: "card-2",
        title: "Implement",
        wave: 2,
        producer: false,
        dependsOn: ["shared"],
        status: "implementing",
        worktreePath: "/tmp/pay",
        branch: "initiative/pay",
        runId: "run-2",
      },
    ],
    changeset: [],
    feedback: null,
    providerSlug: "claude_code",
    createdAtUnixMs: 1,
    approvedAtUnixMs: 2,
    registryCommit: null,
    reposDone: 1,
    currentWave: 2,
    notes: [],
    ...partial,
  };
}

describe("initiative counts in Mission Control", () => {
  it("counts a running initiative as one item and hides its child runs", () => {
    const items = [initiative({})];
    expect(runningInitiativeCount(items)).toBe(1);
    expect([...initiativeRunIds(items)].sort()).toEqual(["run-1", "run-2"]);
    expect([...initiativeCardIds(items)].sort()).toEqual(["card-1", "card-2"]);
  });

  it("counts an initiative that waits for contract approval as needs you", () => {
    expect(needsInitiativeCount([initiative({ status: "awaiting_contract_approval" })])).toBe(1);
  });

  it("reads the card id of a board Needs you row", () => {
    expect(
      needsYouCardId({
        id: "board:approval:a1",
        group: "board",
        cardId: "card-1",
        cardTitle: "Publish",
        reason: "pending_approval",
      }),
    ).toBe("card-1");
  });
});
