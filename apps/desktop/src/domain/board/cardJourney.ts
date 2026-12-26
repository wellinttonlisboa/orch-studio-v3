import type { BoardCard } from "@/domain/board/card";
import type { CardJourneyStep, CardJourneyStepView } from "@/domain/board/cardJourneyStep";
import type { NextCardActivity } from "@/domain/board/cardReconcile";

export type CardJourney = {
  card: BoardCard;
  currentStep: CardJourneyStep;
  steps: CardJourneyStepView[];
  pendingGate: string | null;
  nextActivity: NextCardActivity;
};
