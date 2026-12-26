import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { NextCardActivity } from "@/domain/board/cardReconcile";
import type { CardStatus } from "@/domain/board/cardStatus";

export type CardJourneyAdvanceBlockReason =
  | { key: "cardJourney.transition.blocked.withAgent" }
  | { key: "cardJourney.transition.blocked.openQuestions"; count: number }
  | { key: "cardJourney.transition.blocked.pendingGate"; gate: string }
  | { key: "cardJourney.transition.blocked.agentBusy" }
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
  nextStep: CardJourneyStep | null;
  cardStatus: CardStatus;
  approvedGates: readonly string[];
  pendingGate: string | null;
  nextActivity: NextCardActivity | null;
  openBlockingQuestionCount: number;
};

export function deriveCardJourneyAdvanceBlock(
  input: DeriveCardJourneyAdvanceBlockInput,
): CardJourneyAdvanceGuard {
  if (!input.nextStep) {
    return { blocked: true, reason: { key: "cardJourney.transition.blocked.noNextStep" } };
  }
  if (input.cardStatus === "with_agent") {
    return { blocked: true, reason: { key: "cardJourney.transition.blocked.withAgent" } };
  }
  if (input.openBlockingQuestionCount > 0) {
    return {
      blocked: true,
      reason: {
        key: "cardJourney.transition.blocked.openQuestions",
        count: input.openBlockingQuestionCount,
      },
    };
  }
  if (input.pendingGate && !input.approvedGates.includes(input.pendingGate)) {
    return {
      blocked: true,
      reason: { key: "cardJourney.transition.blocked.pendingGate", gate: input.pendingGate },
    };
  }
  if (input.nextActivity?.kind === "wait_for_agent_slot") {
    return { blocked: true, reason: { key: "cardJourney.transition.blocked.agentBusy" } };
  }
  if (input.nextActivity?.kind === "run_skill") {
    return { blocked: true, reason: { key: "cardJourney.transition.blocked.withAgent" } };
  }
  return { blocked: false };
}
