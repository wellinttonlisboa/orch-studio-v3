import type { BoardCard } from "@/domain/board/card";
import type { CardJourneyStep, CardJourneyStepView } from "@/domain/board/cardJourneyStep";

export type CardJourney = {
  card: BoardCard;
  currentStep: CardJourneyStep;
  steps: CardJourneyStepView[];
  pendingGate: string | null;
};
