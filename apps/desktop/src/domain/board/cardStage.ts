/** Stages with work to do, in order. */
export const CARD_WORK_STAGES = [
  "specify",
  "plan",
  "tasks",
  "implement",
  "review",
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
export type CardJourneyTab = "refine" | "plan" | "tasks" | "live" | "review" | "rollout";

const PROGRESS: readonly string[] = ["completed", "active", "blocked", "pending"];

const STAGE_TAB: Record<CardStage, CardJourneyTab> = {
  specify: "refine",
  plan: "plan",
  tasks: "tasks",
  implement: "live",
  review: "review",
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

/** The stage ahead by hand; delivering is up to the rollout. */
export function nextCardStage(stage: CardStage): CardWorkStage | null {
  return stage === "done" ? null : (CARD_WORK_STAGES[CARD_WORK_STAGES.indexOf(stage) + 1] ?? null);
}

export function previousCardStage(stage: CardStage): CardWorkStage | null {
  const place = stage === "done" ? CARD_WORK_STAGES.length : CARD_WORK_STAGES.indexOf(stage);
  return CARD_WORK_STAGES[place - 1] ?? null;
}

/** Whether leaving the stage without its document would leave a hole behind. */
export function stageProducesDocument(stage: CardStage): boolean {
  return ["specify", "plan", "tasks", "review"].includes(stage);
}

export function stageToTab(stage: CardStage): CardJourneyTab {
  return STAGE_TAB[stage];
}
