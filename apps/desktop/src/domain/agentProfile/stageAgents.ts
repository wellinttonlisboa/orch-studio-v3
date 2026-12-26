import type { CardWorkStage } from "@/domain/board/cardStage";

/** Who was picked for a stage; what is null is decided by the next level. */
export interface StageAgentChoice {
  profileSlug: string | null;
  providerSlug: string | null;
}

/** Agent that works on a stage. */
export interface ResolvedStageAgent {
  profileSlug: string | null;
  profileName: string | null;
  providerSlug: string;
  origin: "project" | "global" | "automatic";
}

export interface StageAgentRow extends StageAgentChoice {
  stage: CardWorkStage;
  agent: ResolvedStageAgent | null;
  /** Picked profile that was deleted since. */
  missingProfile: string | null;
}

/** Picks of a project, or of every project, and the agent each stage ends up with. */
export interface StageAgents {
  defaultProvider: string | null;
  stages: StageAgentRow[];
}

export const NO_CHOICE: StageAgentChoice = { profileSlug: null, providerSlug: null };
