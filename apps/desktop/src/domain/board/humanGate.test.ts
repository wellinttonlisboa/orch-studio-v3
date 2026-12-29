import { describe, expect, it } from "vitest";
import { documentGate, gateNameKey, journeyGates } from "@/domain/board/humanGate";

describe("decisions about documents", () => {
  it("grow with the card", () => {
    expect(journeyGates("small")).toEqual(["plan"]);
    expect(journeyGates("medium")).toEqual(["spec", "plan"]);
    expect(journeyGates("large")).toEqual(["spec", "plan", "prompts"]);
  });

  it("say that the plan of a small card answers for its spec", () => {
    expect(gateNameKey("plan", "small")).toBe("cardJourney.gate.specAndPlan");
    expect(gateNameKey("plan", "large")).toBe("cardJourney.gate.plan");
  });

  it("leave the verdict and the rollout to their own places", () => {
    expect(documentGate("verdict")).toBeNull();
    expect(documentGate("prompts")).toBe("prompts");
  });
});
