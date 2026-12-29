import { useTranslation } from "react-i18next";
import { useTriggerCardAutoFix } from "@/application/useCases/cardOrchestration/useTriggerCardAutoFix";
import { blocksVerdict, type CardReviewReport, findingsInOrder } from "@/domain/board/cardReview";
import { Button } from "@/presentation/components/ui/button";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";
import { ReviewFindingRow } from "@/presentation/features/card-journey/review/ReviewFindingRow";

type ReviewFindingsProps = {
  projectId: string;
  cardId: string;
  report: CardReviewReport;
  running: boolean;
  onFixing: () => void;
};

/** What the tests, the checks, and the agent found, and what can be done about it. */
export function ReviewFindings({
  projectId,
  cardId,
  report,
  running,
  onFixing,
}: ReviewFindingsProps) {
  const { t } = useTranslation();
  const fix = useTriggerCardAutoFix(projectId, cardId);
  const findings = findingsInOrder(report.findings);
  const serious = findings.filter(blocksVerdict).length;
  const { iteration, maxIterations } = report.autoFix;
  const spent = iteration >= maxIterations;
  const start = (findingIds: string[]) => fix.mutate(findingIds, { onSuccess: onFixing });
  const said = report.codeReviewSummary;

  return (
    <ReviewBox
      title={t("cardReview.findings.title")}
      aside={t("cardReview.findings.open", {
        count: findings.filter((own) => !own.resolved).length,
      })}
      data-testid="card-review-findings"
    >
      {said ? (
        <div className="border-t border-border-hairline px-4 py-3 text-[13.5px] text-text-secondary">
          {report.codeReviewed ? null : (
            <p className="pb-1 font-medium text-status-amber">{t("cardReview.findings.unread")}</p>
          )}
          <p className="line-clamp-6 whitespace-pre-wrap">{said}</p>
        </div>
      ) : null}
      {findings.length === 0 ? (
        <p className="border-t border-border-hairline px-4 py-4 text-[13.5px] text-text-secondary">
          {t(report.codeReviewed ? "cardReview.findings.none" : "cardReview.findings.empty")}
        </p>
      ) : (
        <ul>
          {findings.map((finding) => (
            <ReviewFindingRow
              key={finding.id}
              projectId={projectId}
              cardId={cardId}
              finding={finding}
              busy={running || fix.isPending}
              onFix={() => start([finding.id])}
            />
          ))}
        </ul>
      )}
      {serious > 0 ? (
        <div className="flex flex-wrap items-center gap-3 border-t border-border-hairline px-4 py-3">
          <Button
            size="sm"
            disabled={running || fix.isPending || spent}
            data-testid="card-review-fix-all"
            onClick={() => start([])}
          >
            {t("cardReview.actions.fixSerious", { count: serious })}
          </Button>
          <p className="flex-1 text-[12.5px] text-text-muted">
            {t(spent ? "cardReview.fix.spent" : "cardReview.fix.rounds", {
              current: iteration,
              max: maxIterations,
            })}
          </p>
        </div>
      ) : null}
    </ReviewBox>
  );
}
