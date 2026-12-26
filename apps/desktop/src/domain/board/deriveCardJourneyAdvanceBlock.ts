import type { NextCardActivity } from "@/domain/board/cardReconcile";
import {
  type CardStage,
  type CardWorkStage,
  stageProducesDocument,
} from "@/domain/board/cardStage";

export type CardJourneyAdvanceBlockReason =
  | { key: "cardJourney.transition.blocked.withAgent" }
  | { key: "cardJourney.transition.blocked.openQuestions"; count: number }
  | { key: "cardJourney.transition.blocked.pendingGate"; gate: string }
  | { key: "cardJourney.transition.blocked.missingDocument" }
  | { key: "cardJourney.transition.blocked.noNextStep" };

export type CardJourneyAdvanceBlock = {
  blocked: true;
  reason: CardJourneyAdvanceBlockReason;
};

export type CardJourneyAdvanceAllow = {
  blocked: false;
};

export type CardJourneyAdvanceGuard = CardJourneyAdvanceBlock | CardJourneyAdvanceAllow;

type DeriveCardJourneyAdvanceBlockInput = {
  stage: CardStage;
  nextStage: CardWorkStage | null;
  pendingGate: string | null;
  nextActivity: NextCardActivity | null;
  openBlockingQuestionCount: number;
};

function blocked(reason: CardJourneyAdvanceBlockReason): CardJourneyAdvanceBlock {
  return { blocked: true, reason };
}

export function deriveCardJourneyAdvanceBlock(
  input: DeriveCardJourneyAdvanceBlockInput,
): CardJourneyAdvanceGuard {
  const { nextActivity, stage } = input;
  if (!input.nextStage) {
    return blocked({ key: "cardJourney.transition.blocked.noNextStep" });
  }
  if (nextActivity?.kind === "wait_for_agent_slot") {
    return blocked({ key: "cardJourney.transition.blocked.withAgent" });
  }
  if (input.openBlockingQuestionCount > 0) {
    return blocked({
      key: "cardJourney.transition.blocked.openQuestions",
      count: input.openBlockingQuestionCount,
    });
  }
  if (input.pendingGate) {
    return blocked({
      key: "cardJourney.transition.blocked.pendingGate",
      gate: input.pendingGate,
    });
  }
  const workMissing =
    nextActivity?.kind === "scaffold_spec" ||
    (nextActivity?.kind === "run_stage" && nextActivity.stage === stage);
  if (workMissing && stageProducesDocument(stage)) {
    return blocked({ key: "cardJourney.transition.blocked.missingDocument" });
  }
  return { blocked: false };
}
