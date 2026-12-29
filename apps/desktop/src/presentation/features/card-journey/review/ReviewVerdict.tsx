import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSubmitCardVerdict } from "@/application/useCases/cardOrchestration/useSubmitCardVerdict";
import type { CardReviewReport } from "@/domain/board/cardReview";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";

type ReviewVerdictProps = {
  projectId: string;
  cardId: string;
  report: CardReviewReport;
  running: boolean;
};

/** Whether the card goes to the release. Only a person decides it. */
export function ReviewVerdict({ projectId, cardId, report, running }: ReviewVerdictProps) {
  const { t } = useTranslation();
  const submit = useSubmitCardVerdict(projectId, cardId);
  const [notes, setNotes] = useState("");
  const missing = !report.testsCollected || !report.scanCollected;
  const serious = report.openBlockers + report.openMajors;
  const hint = missing
    ? t("cardReview.verdict.needsChecks")
    : serious > 0
      ? t("cardReview.verdict.hasSerious", { count: serious })
      : report.codeReviewed
        ? t("cardReview.verdict.ready")
        : t("cardReview.verdict.notReviewed");
  const busy = running || submit.isPending;
  return (
    <ReviewBox
      title={t("cardReview.step.verdict")}
      aside={t(`cardReview.verdict.${report.verdictApproved ? "approved" : report.verdict}`)}
      data-testid="card-review-verdict"
    >
      <div className="space-y-3 border-t border-border-hairline px-4 py-3.5">
        <p className="text-[13px] text-text-secondary">{hint}</p>
        <Textarea
          rows={2}
          value={notes}
          onChange={(event) => setNotes(event.target.value)}
          placeholder={t("cardReview.verdict.notesPlaceholder")}
          aria-label={t("cardReview.verdict.notesLabel")}
        />
        <div className="flex flex-wrap gap-2">
          <Button
            size="sm"
            disabled={busy || missing || serious > 0}
            data-testid="card-review-approve-verdict"
            onClick={() => submit.mutate({ verdict: "approved", notes })}
          >
            {t("cardReview.actions.approve")}
          </Button>
          <Button
            size="sm"
            variant="outline"
            disabled={busy}
            onClick={() => submit.mutate({ verdict: "changes_requested", notes })}
          >
            {t("cardReview.actions.requestChanges")}
          </Button>
        </div>
      </div>
    </ReviewBox>
  );
}
