import { describe, expect, it } from "vitest";
import { deriveCardJourneyAdvanceBlock } from "@/domain/board/deriveCardJourneyAdvanceBlock";

const READY = {
  stage: "analysis",
  nextStage: "tasks",
  pendingGate: null,
  nextActivity: { kind: "run_stage", stage: "tasks" },
  openBlockingQuestionCount: 0,
} as const;

function reasonFor(change: Partial<Parameters<typeof deriveCardJourneyAdvanceBlock>[0]>) {
  const guard = deriveCardJourneyAdvanceBlock({ ...READY, ...change });
  return guard.blocked ? guard.reason : null;
}

describe("deriveCardJourneyAdvanceBlock", () => {
  it("allows advancing once the work of the stage is there", () => {
    expect(reasonFor({})).toBeNull();
  });

  it("waits for a running agent", () => {
    expect(reasonFor({ nextActivity: { kind: "wait_for_agent_slot" } })).toEqual({
      key: "cardJourney.transition.blocked.withAgent",
    });
  });

  it("waits for answers and decisions", () => {
    expect(reasonFor({ openBlockingQuestionCount: 2 })).toEqual({
      key: "cardJourney.transition.blocked.openQuestions",
      count: 2,
    });
    expect(reasonFor({ pendingGate: "plan" })).toEqual({
      key: "cardJourney.transition.blocked.pendingGate",
      gate: "plan",
    });
  });

  it("asks for the document of the stage, but trusts code written by hand", () => {
    expect(reasonFor({ nextActivity: { kind: "run_stage", stage: "analysis" } })).toEqual({
      key: "cardJourney.transition.blocked.missingDocument",
    });
    expect(
      reasonFor({
        stage: "implement",
        nextStage: "review",
        nextActivity: { kind: "run_stage", stage: "implement" },
      }),
    ).toBeNull();
  });

  it("has nowhere to go from the last stage", () => {
    expect(reasonFor({ nextStage: null })).toEqual({
      key: "cardJourney.transition.blocked.noNextStep",
    });
  });
});
