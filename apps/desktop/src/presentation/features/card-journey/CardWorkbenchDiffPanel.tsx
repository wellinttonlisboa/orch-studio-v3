import { useTranslation } from "react-i18next";
import { useCardReviewReport } from "@/application/useCases/cardOrchestration/useCardReviewReport";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";

type CardWorkbenchDiffPanelProps = {
  projectId: string;
  cardId: string;
};

export function CardWorkbenchDiffPanel({ projectId, cardId }: CardWorkbenchDiffPanelProps) {
  const { t } = useTranslation();
  const reportQuery = useCardReviewReport(projectId, cardId);
  const report = reportQuery.data;

  if (reportQuery.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (!report || report.fileDiffs.length === 0) {
    return <p className="text-sm text-text-muted">{t("specKit.diff.empty")}</p>;
  }

  return (
    <ScrollArea className="h-[24rem] rounded-md border border-border-hairline bg-surface-2 p-3">
      <ul className="space-y-3" data-testid="card-workbench-diffs">
        {report.fileDiffs.map((diff) => (
          <li key={diff.path} className="space-y-1">
            <p className="font-mono text-xs text-text-primary">{diff.path}</p>
            <pre className="max-h-40 overflow-auto whitespace-pre-wrap rounded border border-border-hairline bg-surface-0 p-2 font-mono text-[11px] text-text-secondary">
              {diff.diffExcerpt || t("cardReview.diffs.emptyExcerpt")}
            </pre>
          </li>
        ))}
      </ul>
    </ScrollArea>
  );
}
