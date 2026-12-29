import type { CardSize } from "@/domain/board/cardSize";

/** Documents a person approves on the way to the code. */
export type JourneyHumanGate = "spec" | "plan" | "prompts";

/** The bigger the card, the more it asks. A small one has its spec approved with its plan. */
const GATES: Record<CardSize, readonly JourneyHumanGate[]> = {
  small: ["plan"],
  medium: ["spec", "plan"],
  large: ["spec", "plan", "prompts"],
};

export function journeyGates(size: CardSize): readonly JourneyHumanGate[] {
  return GATES[size];
}

/** The decision that waits, when it is about a document. */
export function documentGate(gate: string | null): JourneyHumanGate | null {
  return GATES.large.find((own) => own === gate) ?? null;
}

/** Name of what is approved: the plan of a small card answers for its spec too. */
export function gateNameKey(gate: JourneyHumanGate, size: CardSize): string {
  return gate === "plan" && size === "small"
    ? "cardJourney.gate.specAndPlan"
    : `cardJourney.gate.${gate}`;
}
