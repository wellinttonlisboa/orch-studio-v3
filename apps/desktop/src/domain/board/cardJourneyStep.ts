/** Nine-step delivery journey (API-aligned tokens). */
export type CardJourneyStep =
  | "refinement"
  | "analysis"
  | "test_design"
  | "tasks"
  | "prompts"
  | "implement"
  | "review"
  | "verdict"
  | "release";

export const CARD_JOURNEY_STEP_ORDER: readonly CardJourneyStep[] = [
  "refinement",
  "analysis",
  "test_design",
  "tasks",
  "prompts",
  "implement",
  "review",
  "verdict",
  "release",
] as const;

export type CardJourneyStepStatus = "completed" | "active" | "blocked" | "pending";

export type CardJourneyStepView = {
  step: CardJourneyStep;
  status: CardJourneyStepStatus;
};

export function parseCardJourneyStep(raw: string): CardJourneyStep | null {
  if ((CARD_JOURNEY_STEP_ORDER as readonly string[]).includes(raw)) {
    return raw as CardJourneyStep;
  }
  switch (raw) {
    case "specify":
      return "refinement";
    case "test-design":
      return "test_design";
    case "implementation":
      return "implement";
    default:
      return null;
  }
}

export function parseCardJourneyStepStatus(raw: string): CardJourneyStepStatus | null {
  switch (raw) {
    case "completed":
    case "active":
    case "blocked":
    case "pending":
      return raw;
    default:
      return null;
  }
}

/** Card journey detail tab selected when the user clicks a step. */
export type CardJourneyTab = "refine" | "plan" | "prompts" | "live" | "review" | "rollout";

export function nextCardJourneyStep(step: CardJourneyStep): CardJourneyStep | null {
  const index = CARD_JOURNEY_STEP_ORDER.indexOf(step);
  if (index < 0 || index >= CARD_JOURNEY_STEP_ORDER.length - 1) {
    return null;
  }
  return CARD_JOURNEY_STEP_ORDER[index + 1] ?? null;
}

export function previousCardJourneyStep(step: CardJourneyStep): CardJourneyStep | null {
  const index = CARD_JOURNEY_STEP_ORDER.indexOf(step);
  if (index <= 0) {
    return null;
  }
  return CARD_JOURNEY_STEP_ORDER[index - 1] ?? null;
}

export function journeyStepToTab(step: CardJourneyStep): CardJourneyTab {
  switch (step) {
    case "refinement":
      return "refine";
    case "analysis":
    case "test_design":
    case "tasks":
      return "plan";
    case "prompts":
      return "prompts";
    case "implement":
      return "live";
    case "review":
    case "verdict":
      return "review";
    case "release":
      return "rollout";
    default:
      return "refine";
  }
}
