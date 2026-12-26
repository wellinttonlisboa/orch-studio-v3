import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { Badge } from "@/presentation/components/ui/badge";

export function CardQualitySection({ projectId, cardId }: { projectId: string; cardId: string }) {
  const { t } = useTranslation();
  const { quality } = useGateways();

  const summaryQuery = useQuery({
    queryKey: ["quality", "card", projectId, cardId, quality.kind],
    queryFn: () => quality.getCardSummary(projectId, cardId),
  });

  const summary = summaryQuery.data;
  if (!summary || summary.totalRuns === 0) {
    return null;
  }

  return (
    <div className="space-y-2 rounded-md border border-border-hairline bg-surface-2 p-3">
      <h3 className="text-sm font-medium text-text-primary">{t("quality.card.title")}</h3>
      <p className="text-xs text-text-secondary">
        {t("quality.card.summary", {
          runs: summary.totalRuns,
          tokens: summary.totalTokens,
          cost: summary.totalCostUsd.toFixed(4),
          pass: (summary.gatePassRate * 100).toFixed(0),
        })}
      </p>
      <Badge variant="outline">
        {t("quality.card.passRate", { value: (summary.gatePassRate * 100).toFixed(1) })}
      </Badge>
    </div>
  );
}
