import type { TFunction } from "i18next";
import type { CardJourneyAdvanceBlockReason } from "@/domain/board/deriveCardJourneyAdvanceBlock";

export function formatCardJourneyAdvanceBlockHint(
  t: TFunction,
  reason: CardJourneyAdvanceBlockReason,
): string {
  switch (reason.key) {
    case "cardJourney.transition.blocked.withAgent":
      return t("cardJourney.transition.blocked.withAgent");
    case "cardJourney.transition.blocked.openQuestions":
      return t("cardJourney.transition.blocked.openQuestions", { count: reason.count });
    case "cardJourney.transition.blocked.pendingGate":
      return t("cardJourney.transition.blocked.pendingGate", { gate: reason.gate });
    case "cardJourney.transition.blocked.missingDocument":
      return t("cardJourney.transition.blocked.missingDocument");
    case "cardJourney.transition.blocked.noNextStep":
      return t("cardJourney.transition.blocked.noNextStep");
    default: {
      const _exhaustive: never = reason;
      return _exhaustive;
    }
  }
}
