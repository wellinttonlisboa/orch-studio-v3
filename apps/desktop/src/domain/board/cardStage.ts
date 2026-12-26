/** Stages with work to do, in order. */
export const CARD_WORK_STAGES = [
  "specify",
  "analysis",
  "test_design",
  "tasks",
  "prompts",
  "implement",
  "review",
  "verdict",
  "release",
] as const;

/** A stage hooks, checks, and automations attach to. */
export type CardWorkStage = (typeof CARD_WORK_STAGES)[number];

/** Where a card stands: the only thing stored about its progress. */
export type CardStage = CardWorkStage | "done";

export type CardStageProgress = "completed" | "active" | "blocked" | "pending";

export type CardStageView = {
  stage: CardWorkStage;
  progress: CardStageProgress;
};

/** Card detail tab selected when the user clicks a stage. */
export type CardJourneyTab = "refine" | "plan" | "prompts" | "live" | "review" | "rollout";

const PROGRESS: readonly string[] = ["completed", "active", "blocked", "pending"];

const STAGE_TAB: Record<CardStage, CardJourneyTab> = {
  specify: "refine",
  analysis: "plan",
  test_design: "plan",
  tasks: "plan",
  prompts: "prompts",
  implement: "live",
  review: "review",
  verdict: "review",
  release: "rollout",
  done: "rollout",
};

export function parseCardWorkStage(raw: string): CardWorkStage | null {
  return CARD_WORK_STAGES.find((stage) => stage === raw) ?? null;
}

export function parseCardStage(raw: string): CardStage | null {
  return raw === "done" ? raw : parseCardWorkStage(raw);
}

export function parseCardStageProgress(raw: string): CardStageProgress | null {
  return PROGRESS.includes(raw) ? (raw as CardStageProgress) : null;
}

function position(stage: CardStage): number {
  return stage === "done" ? CARD_WORK_STAGES.length : CARD_WORK_STAGES.indexOf(stage);
}

/** Next stage of the track by hand; delivering is up to the rollout. */
export function nextCardStage(
  stage: CardStage,
  activeStages: readonly CardStage[],
): CardWorkStage | null {
  return (
    CARD_WORK_STAGES.find(
      (candidate) => position(candidate) > position(stage) && activeStages.includes(candidate),
    ) ?? null
  );
}

export function previousCardStage(
  stage: CardStage,
  activeStages: readonly CardStage[],
): CardWorkStage | null {
  return (
    CARD_WORK_STAGES.filter(
      (candidate) => position(candidate) < position(stage) && activeStages.includes(candidate),
    ).at(-1) ?? null
  );
}

/** Whether leaving the stage without its document would leave a hole behind. */
export function stageProducesDocument(stage: CardStage): boolean {
  return ["specify", "analysis", "tasks", "prompts", "review"].includes(stage);
}

export function stageToTab(stage: CardStage): CardJourneyTab {
  return STAGE_TAB[stage];
}
