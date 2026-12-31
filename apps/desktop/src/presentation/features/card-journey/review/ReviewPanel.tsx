import { useTranslation } from "react-i18next";
import { useCardReviewReport } from "@/application/useCases/cardOrchestration/useCardReviewReport";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import { ReviewFiles } from "@/presentation/features/card-journey/review/ReviewFiles";
import { ReviewFindings } from "@/presentation/features/card-journey/review/ReviewFindings";
import { ReviewSteps } from "@/presentation/features/card-journey/review/ReviewSteps";
import { ReviewVerdict } from "@/presentation/features/card-journey/review/ReviewVerdict";
import { ReviewWho } from "@/presentation/features/card-journey/review/ReviewWho";

type ReviewPanelProps = {
  projectId: string;
  cardId: string;
  runs: AgentRunSummary[];
  /** An agent works on the card now. */
  running: boolean;
  once: StageAgentChoice;
  onOnceChange: (choice: StageAgentChoice) => void;
  /** Has an agent read the changes. */
  onReview: () => void;
  /** An agent began to fix what was found. */
  onFixing: () => void;
};

/** Tests, checks, the code review, and the verdict of a person. */
export function ReviewPanel(props: ReviewPanelProps) {
  const { projectId, cardId, runs, running } = props;
  const { t } = useTranslation();
  const query = useCardReviewReport(projectId, cardId);
  const report = query.data;

  if (query.isLoading) {
    return <p className="text-sm">{t("state.loading")}</p>;
  }
  if (!report) {
    return <p className="text-sm text-destructive">{t("cardReview.loadError")}</p>;
  }
  return (
    <div className="@container min-w-0">
      <div
        className="grid items-start gap-4 @min-[720px]:grid-cols-[300px_minmax(0,1fr)]"
        data-testid="card-review-panel"
      >
        <div className="space-y-3.5">
          <ReviewSteps
            projectId={projectId}
            cardId={cardId}
            report={report}
            running={running}
            onReview={props.onReview}
          />
          <ReviewWho
            projectId={projectId}
            runs={runs}
            once={props.once}
            onOnceChange={props.onOnceChange}
          />
          <ReviewFiles files={report.fileDiffs} />
        </div>
        <div className="space-y-3.5">
          <ReviewFindings
            projectId={projectId}
            cardId={cardId}
            report={report}
            running={running}
            onFixing={props.onFixing}
          />
          <ReviewVerdict projectId={projectId} cardId={cardId} report={report} running={running} />
        </div>
      </div>
    </div>
  );
}
