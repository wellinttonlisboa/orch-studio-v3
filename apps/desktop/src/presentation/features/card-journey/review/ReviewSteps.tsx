import { Check, Circle, CircleX, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useRunCardReviewChecks } from "@/application/useCases/cardOrchestration/useRunCardReviewChecks";
import type { CardReviewReport } from "@/domain/board/cardReview";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";

type ReviewStepsProps = {
  projectId: string;
  cardId: string;
  report: CardReviewReport;
  running: boolean;
  onReview: () => void;
};

type State = "done" | "attention" | "failed" | "todo";

const MARK: Record<State, ReactNode> = {
  done: <Check className="size-4 text-status-emerald" aria-hidden />,
  attention: <TriangleAlert className="size-4 text-status-amber" aria-hidden />,
  failed: <CircleX className="size-4 text-status-rose" aria-hidden />,
  todo: <Circle className="size-4 text-text-muted" aria-hidden />,
};

function Step({ state, title, text }: { state: State; title: string; text: string }) {
  return (
    <li className="flex gap-2.5 border-t border-border-hairline px-3.5 py-2.5">
      <span className="pt-0.5">{MARK[state]}</span>
      <span className="min-w-0">
        <span className="block text-[13px] font-semibold">{title}</span>
        <span className="block text-[12.5px] text-text-muted">{text}</span>
      </span>
    </li>
  );
}

/** What was done to judge the changes, and what is still to do. */
export function ReviewSteps({ projectId, cardId, report, running, onReview }: ReviewStepsProps) {
  const { t } = useTranslation();
  const checks = useRunCardReviewChecks(projectId, cardId);
  const open = report.findings.filter((own) => !own.resolved);
  const failed = (prefix: string) => open.some((own) => own.id.startsWith(prefix));
  const found = open.filter((own) => own.id.startsWith("review-")).length;
  const ran = report.testResults.filter((own) => own.passed + own.failed > 0);

  const tests: State = !report.testsCollected ? "todo" : failed("test-") ? "failed" : "done";
  const scan: State = !report.scanCollected ? "todo" : failed("scan-") ? "failed" : "done";
  const review: State = !report.codeReviewed ? "todo" : found > 0 ? "attention" : "done";
  const verdict: State = report.verdictApproved ? "done" : "todo";
  const testsText = !report.testsCollected
    ? t("cardReview.step.notRun")
    : ran.length === 0
      ? t("cardReview.tests.noCommand")
      : t(tests === "failed" ? "cardReview.tests.failed" : "cardReview.tests.passed");
  const busy = running || checks.isPending;
  const ready = report.testsCollected && report.scanCollected;

  return (
    <ReviewBox
      title={t("cardStage.review")}
      aside={t("cardJourney.pane.doneOf", {
        done: [tests, scan, review, verdict].filter((own) => own === "done").length,
        total: 4,
      })}
      data-testid="card-review-steps"
    >
      <ul>
        <Step state={tests} title={t("cardReview.step.tests")} text={testsText} />
        <Step
          state={scan}
          title={t("cardReview.step.checks")}
          text={t(
            scan === "todo"
              ? "cardReview.step.notRun"
              : scan === "failed"
                ? "cardReview.finding.scan"
                : "cardReview.step.checksPassed",
          )}
        />
        <Step
          state={review}
          title={t("cardReview.step.codeReview")}
          text={
            report.codeReviewed
              ? t("cardReview.step.found", { count: found })
              : t("cardReview.step.notRun")
          }
        />
        <Step
          state={verdict}
          title={t("cardReview.step.verdict")}
          text={t(`cardReview.verdict.${report.verdictApproved ? "approved" : report.verdict}`)}
        />
      </ul>
      <div className="flex flex-wrap gap-2 border-t border-border-hairline p-3">
        <Button
          size="sm"
          variant={ready ? "outline" : "default"}
          disabled={busy}
          data-testid="card-review-run-checks"
          onClick={() => checks.mutate()}
        >
          {checks.isPending ? <Spinner /> : null}
          {t(ready ? "cardReview.actions.runChecksAgain" : "cardReview.actions.runChecks")}
        </Button>
        <Button
          size="sm"
          variant={ready && !report.codeReviewed ? "default" : "outline"}
          disabled={busy}
          data-testid="card-review-run-review"
          onClick={onReview}
        >
          {t(report.codeReviewed ? "cardReview.actions.reviewAgain" : "cardReview.actions.review")}
        </Button>
      </div>
    </ReviewBox>
  );
}
