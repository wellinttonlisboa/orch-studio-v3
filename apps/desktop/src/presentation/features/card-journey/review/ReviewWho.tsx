import { useTranslation } from "react-i18next";
import { useStageAgents } from "@/application/useCases/agentProfile/useStageAgents";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { NO_CHOICE, type StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import { otherReviewer } from "@/domain/board/cardReview";
import { Button } from "@/presentation/components/ui/button";
import { Facts } from "@/presentation/components/ui/facts";
import { ReviewBox } from "@/presentation/features/card-journey/review/ReviewBox";
import { useCliName } from "@/presentation/hooks/useCliName";

type ReviewWhoProps = {
  projectId: string;
  runs: AgentRunSummary[];
  once: StageAgentChoice;
  onOnceChange: (choice: StageAgentChoice) => void;
};

/** Who wrote the code and who reads it. Another one is suggested when they are the same. */
export function ReviewWho({ projectId, runs, once, onOnceChange }: ReviewWhoProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const row = useStageAgents(projectId).data?.stages.find((own) => own.stage === "review");
  const installed = (useDetectedAgents().data?.agents ?? [])
    .filter((own) => own.installed)
    .map((own) => own.kind);
  const author = runs.find((own) => own.run.stage === "implement")?.run.providerSlug ?? null;
  const reviewer = once.providerSlug ?? row?.agent?.providerSlug ?? null;
  const other = otherReviewer(reviewer, author, installed);

  return (
    <ReviewBox title={t("cardReview.who.title")} data-testid="card-review-who">
      <div className="space-y-2.5 border-t border-border-hairline px-3.5 py-3">
        <Facts
          facts={[
            {
              label: t("cardReview.who.reviewer"),
              value: reviewer ? cliName(reviewer) : t("cardReview.who.nobody"),
            },
            ...(author ? [{ label: t("cardReview.who.author"), value: cliName(author) }] : []),
          ]}
        />
        {other ? (
          <>
            <p className="text-[12.5px] text-text-secondary">{t("cardReview.who.same")}</p>
            <Button
              size="sm"
              variant="outline"
              data-testid="card-review-other"
              // The agent of the stage may belong to one CLI only.
              onClick={() => onOnceChange({ ...once, providerSlug: other })}
            >
              {t("cardReview.who.use", { name: cliName(other) })}
            </Button>
          </>
        ) : once.providerSlug ? (
          <Button size="sm" variant="ghost" onClick={() => onOnceChange(NO_CHOICE)}>
            {t("cardReview.who.usual")}
          </Button>
        ) : null}
      </div>
    </ReviewBox>
  );
}
