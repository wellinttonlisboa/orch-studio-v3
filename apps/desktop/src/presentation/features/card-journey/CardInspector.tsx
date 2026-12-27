import { useTranslation } from "react-i18next";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import type { CardStage } from "@/domain/board/cardStage";
import { RunFactsPanes } from "@/presentation/components/agent-run/RunFactsPanes";
import { Pane } from "@/presentation/components/ui/pane";
import { CardSprintSelect } from "@/presentation/features/card-journey/CardSprintSelect";
import { CardWorkbenchAssistedExit } from "@/presentation/features/card-journey/CardWorkbenchAssistedExit";
import { CardWorkbenchDriftBanner } from "@/presentation/features/card-journey/CardWorkbenchDriftBanner";
import { CardWorkbenchGitHeader } from "@/presentation/features/card-journey/CardWorkbenchGitHeader";
import { StageRunAgent } from "@/presentation/features/card-journey/StageRunAgent";

type CardInspectorProps = {
  projectId: string;
  cardId: string;
  stage: CardStage;
  output: AgentRunOutput | null;
  running: boolean;
  cliName: (slug: string) => string;
  once: StageAgentChoice;
  onOnceChange: (choice: StageAgentChoice) => void;
};

/** Facts of the run on screen, the agent of the next one, the branch of the card, and its sprint. */
export function CardInspector({
  projectId,
  cardId,
  stage,
  output,
  running,
  cliName,
  once,
  onOnceChange,
}: CardInspectorProps) {
  const { t } = useTranslation();
  // In GitLab the branch leaves as the merge request of the card.
  const elsewhere = useProjectHost(projectId).isError;
  return (
    <>
      {output ? <RunFactsPanes output={output} cliName={cliName(output.run.providerSlug)} /> : null}
      {stage === "done" || running ? null : (
        <Pane title={t("cardJourney.pane.nextRun")}>
          <StageRunAgent
            projectId={projectId}
            stage={stage}
            choice={once}
            onChange={onOnceChange}
          />
        </Pane>
      )}
      <Pane title={t("cardJourney.pane.branch")}>
        <div className="space-y-3">
          <CardWorkbenchGitHeader projectId={projectId} cardId={cardId} />
          <CardWorkbenchDriftBanner projectId={projectId} cardId={cardId} />
          {elsewhere ? <CardWorkbenchAssistedExit projectId={projectId} cardId={cardId} /> : null}
        </div>
      </Pane>
      <Pane title={t("cardJourney.pane.sprint")}>
        <CardSprintSelect projectId={projectId} cardId={cardId} />
      </Pane>
    </>
  );
}
