import { useTranslation } from "react-i18next";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentRunOutput } from "@/domain/agentRun/agentRun";
import type { BoardCard } from "@/domain/board/card";
import { RunFactsPanes } from "@/presentation/components/agent-run/RunFactsPanes";
import { Pane } from "@/presentation/components/ui/pane";
import { CardFactsPane } from "@/presentation/features/card-journey/CardFactsPane";
import { CardSprintSelect } from "@/presentation/features/card-journey/CardSprintSelect";
import { CardWorkbenchAssistedExit } from "@/presentation/features/card-journey/CardWorkbenchAssistedExit";
import { CardWorkbenchDriftBanner } from "@/presentation/features/card-journey/CardWorkbenchDriftBanner";
import { CardWorkbenchGitHeader } from "@/presentation/features/card-journey/CardWorkbenchGitHeader";
import { StageRunAgent } from "@/presentation/features/card-journey/StageRunAgent";
import { TaskByTaskSwitch } from "@/presentation/features/card-journey/TaskByTaskSwitch";

type CardInspectorProps = {
  projectId: string;
  card: BoardCard;
  output: AgentRunOutput | null;
  running: boolean;
  cliName: (slug: string) => string;
  once: StageAgentChoice;
  onOnceChange: (choice: StageAgentChoice) => void;
  eachTask: boolean;
  onEachTaskChange: (eachTask: boolean) => void;
};

/** Facts of the run on screen, the agent of the next one, the branch of the card, and its sprint. */
export function CardInspector({
  projectId,
  card,
  output,
  running,
  cliName,
  once,
  onOnceChange,
  eachTask,
  onEachTaskChange,
}: CardInspectorProps) {
  const { t } = useTranslation();
  // In GitLab the branch leaves as the merge request of the card.
  const elsewhere = useProjectHost(projectId).isError;
  return (
    <>
      {output ? <RunFactsPanes output={output} cliName={cliName(output.run.providerSlug)} /> : null}
      {card.stage === "done" || running ? null : (
        <Pane title={t("cardJourney.pane.nextRun")}>
          <StageRunAgent
            projectId={projectId}
            stage={card.stage}
            choice={once}
            onChange={onOnceChange}
          />
          {card.stage === "implement" ? (
            <TaskByTaskSwitch checked={eachTask} onChange={onEachTaskChange} />
          ) : null}
        </Pane>
      )}
      <CardFactsPane projectId={projectId} card={card} />
      <Pane title={t("cardJourney.pane.branch")}>
        <div className="space-y-3">
          <CardWorkbenchGitHeader projectId={projectId} cardId={card.id} />
          <CardWorkbenchDriftBanner projectId={projectId} cardId={card.id} />
          {elsewhere ? <CardWorkbenchAssistedExit projectId={projectId} cardId={card.id} /> : null}
        </div>
      </Pane>
      <Pane title={t("cardJourney.pane.sprint")}>
        <CardSprintSelect projectId={projectId} cardId={card.id} />
      </Pane>
    </>
  );
}
