import { cva } from "class-variance-authority";
import { useTranslation } from "react-i18next";
import { useDismissReviewFinding } from "@/application/useCases/cardOrchestration/useDismissReviewFinding";
import { blocksVerdict, type ReviewFinding, reviewArea } from "@/domain/board/cardReview";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { DismissFinding } from "@/presentation/features/card-journey/review/DismissFinding";
import { useFindingTitle } from "@/presentation/features/card-journey/review/useFindingTitle";
import { cn } from "@/presentation/lib/cn";

const severityBadge = cva("shrink-0 border-transparent", {
  variants: {
    severity: {
      blocker: "bg-status-rose/18 text-status-rose",
      major: "bg-status-rose/18 text-status-rose",
      minor: "bg-status-amber/18 text-status-amber",
      nit: "bg-surface-interactive text-text-secondary",
    },
  },
});

type ReviewFindingRowProps = {
  projectId: string;
  cardId: string;
  finding: ReviewFinding;
  busy: boolean;
  onFix: () => void;
};

/** One problem: where it is, why it matters, how to fix it, and what a person decides. */
export function ReviewFindingRow({
  projectId,
  cardId,
  finding,
  busy,
  onFix,
}: ReviewFindingRowProps) {
  const { t } = useTranslation();
  const titleOf = useFindingTitle();
  const dismiss = useDismissReviewFinding(projectId, cardId);
  const area = reviewArea(finding.reference);
  const about = area ? t(`cardReview.area.${area}`) : finding.reference;
  const place = finding.id.startsWith("review-")
    ? [finding.filePath, finding.line].filter(Boolean).join(":")
    : "";
  const output = finding.id.startsWith("scan-command-") ? finding.message : null;
  return (
    <li
      className="flex items-start gap-3 border-t border-border-hairline px-4 py-3.5"
      data-testid={`card-review-finding-${finding.id}`}
    >
      <Badge
        className={cn(
          "mt-0.5 w-[84px] justify-center",
          severityBadge({ severity: finding.resolved ? "nit" : finding.severity }),
        )}
      >
        {t(`cardReview.severity.${finding.severity}`)}
      </Badge>
      <div className="min-w-0 flex-1 space-y-2">
        <div>
          <p
            className={cn(
              "text-sm font-semibold break-words",
              finding.resolved && "text-text-secondary",
            )}
          >
            {titleOf(finding)}
          </p>
          {place || about ? (
            <p className="pt-0.5 text-[12.5px] text-text-muted">
              {place ? <span className="font-mono text-xs break-all">{place}</span> : null}
              {place && about ? " · " : null}
              {about}
            </p>
          ) : null}
          {finding.dismissal ? (
            <p className="pt-0.5 text-[12.5px] text-text-muted">
              {t("cardReview.dismiss.because", { reason: finding.dismissal })}
            </p>
          ) : null}
        </div>
        {finding.resolved ? null : (
          <>
            {finding.explanation ? (
              <div className="text-[13.5px] text-text-secondary">
                <MarkdownText text={finding.explanation} />
              </div>
            ) : null}
            {finding.suggestion ? (
              <div className="text-[13.5px]">
                <p className="font-semibold">{t("cardReview.findings.suggestion")}</p>
                <div className="text-text-secondary">
                  <MarkdownText text={finding.suggestion} />
                </div>
              </div>
            ) : null}
            {output ? (
              <pre className="max-h-48 overflow-auto rounded-md bg-surface-canvas p-2 text-xs">
                {output}
              </pre>
            ) : null}
          </>
        )}
        <div className="flex flex-wrap gap-2">
          {finding.dismissal ? (
            <Button
              size="sm"
              variant="outline"
              disabled={dismiss.isPending}
              onClick={() => dismiss.mutate({ findingId: finding.id, reason: null })}
            >
              {t("cardReview.dismiss.undo")}
            </Button>
          ) : (
            <>
              <Button
                size="sm"
                variant={blocksVerdict(finding) ? "secondary" : "outline"}
                disabled={busy}
                data-testid={`card-review-fix-${finding.id}`}
                onClick={onFix}
              >
                {t("cardReview.actions.fix")}
              </Button>
              <DismissFinding
                busy={dismiss.isPending}
                onDismiss={(reason) => dismiss.mutate({ findingId: finding.id, reason })}
              />
            </>
          )}
        </div>
      </div>
    </li>
  );
}
