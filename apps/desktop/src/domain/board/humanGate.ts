/** Primary journey gates shown as Gate 1–3 in the UI. */
export const JOURNEY_HUMAN_GATES = ["spec", "plan", "prompts"] as const;

export type JourneyHumanGate = (typeof JOURNEY_HUMAN_GATES)[number];
