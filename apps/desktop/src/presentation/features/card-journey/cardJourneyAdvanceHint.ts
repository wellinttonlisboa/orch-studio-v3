import type { TFunction } from "i18next";
import type { CardSize } from "@/domain/board/cardSize";
import type { CardJourneyAdvanceBlockReason } from "@/domain/board/deriveCardJourneyAdvanceBlock";
import { documentGate, gateNameKey } from "@/domain/board/humanGate";

function gateName(t: TFunction, gate: string, size: CardSize): string {
  const document = documentGate(gate);
  return document ? t(gateNameKey(document, size)) : t("cardReview.step.verdict");
}

export function formatCardJourneyAdvanceBlockHint(
  t: TFunction,
  reason: CardJourneyAdvanceBlockReason,
  size: CardSize,
): string {
  switch (reason.key) {
    case "cardJourney.transition.blocked.withAgent":
      return t("cardJourney.transition.blocked.withAgent");
    case "cardJourney.transition.blocked.openQuestions":
      return t("cardJourney.transition.blocked.openQuestions", { count: reason.count });
    case "cardJourney.transition.blocked.pendingGate":
      return t("cardJourney.transition.blocked.pendingGate", {
        gate: gateName(t, reason.gate, size),
      });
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
