import { useTranslation } from "react-i18next";
import type { ReviewFinding } from "@/domain/board/cardReview";

/** What the app itself found has a name in every language; what an agent wrote stays as it is. */
export function useFindingTitle(): (finding: ReviewFinding) => string {
  const { t } = useTranslation();
  return ({ id, message }) => {
    const level = /^test-(unit|integration|e2e)$/.exec(id)?.[1];
    if (level) {
      return t("cardReview.finding.tests", { level: t(`cardReview.testLevel.${level}`) });
    }
    if (id.startsWith("scan-command-")) {
      return t("cardReview.finding.scan");
    }
    return id.startsWith("scan-gate-") ? t("cardReview.finding.gate", { name: message }) : message;
  };
}
