import { describe, expect, it } from "vitest";
import { deriveCardJourneyAdvanceBlock } from "@/domain/board/deriveCardJourneyAdvanceBlock";

describe("deriveCardJourneyAdvanceBlock", () => {
  it("blocks when agent holds the card", () => {
    const guard = deriveCardJourneyAdvanceBlock({
      nextStep: "analysis",
      cardStatus: "with_agent",
      approvedGates: ["spec"],
      pendingGate: null,
      nextActivity: null,
      openBlockingQuestionCount: 0,
    });
    expect(guard).toEqual({
      blocked: true,
      reason: { key: "cardJourney.transition.blocked.withAgent" },
    });
  });

  it("blocks when blocking questions remain open", () => {
    const guard = deriveCardJourneyAdvanceBlock({
      nextStep: "analysis",
      cardStatus: "waiting",
      approvedGates: ["spec"],
      pendingGate: null,
      nextActivity: null,
      openBlockingQuestionCount: 2,
    });
    expect(guard.blocked).toBe(true);
    if (guard.blocked) {
      expect(guard.reason).toEqual({
        key: "cardJourney.transition.blocked.openQuestions",
        count: 2,
      });
    }
  });

  it("blocks when a required gate is still pending", () => {
    const guard = deriveCardJourneyAdvanceBlock({
      nextStep: "analysis",
      cardStatus: "waiting",
      approvedGates: ["spec"],
      pendingGate: "plan",
      nextActivity: { kind: "await_human_gate", gate: "plan" },
      openBlockingQuestionCount: 0,
    });
    expect(guard).toEqual({
      blocked: true,
      reason: { key: "cardJourney.transition.blocked.pendingGate", gate: "plan" },
    });
  });

  it("allows advance when prerequisites are satisfied", () => {
    const guard = deriveCardJourneyAdvanceBlock({
      nextStep: "analysis",
      cardStatus: "waiting",
      approvedGates: ["spec", "plan"],
      pendingGate: null,
      nextActivity: { kind: "test_run" },
      openBlockingQuestionCount: 0,
    });
    expect(guard).toEqual({ blocked: false });
  });
});
