import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentRunOutput } from "@/domain/board/agentRun";
import type { CardStage } from "@/domain/board/cardStage";
import { Pane } from "@/presentation/components/ui/pane";
import { CardWorkbenchAssistedExit } from "@/presentation/features/card-journey/CardWorkbenchAssistedExit";
import { CardWorkbenchDriftBanner } from "@/presentation/features/card-journey/CardWorkbenchDriftBanner";
import { CardWorkbenchGitHeader } from "@/presentation/features/card-journey/CardWorkbenchGitHeader";
import { RunFactsPanes } from "@/presentation/features/card-journey/run/RunFactsPanes";
import { StageRunAgent } from "@/presentation/features/card-journey/StageRunAgent";
import { SessionDurableToolbar } from "@/presentation/features/sessions/SessionDurableToolbar";

type CardInspectorProps = {
  projectId: string;
  cardId: string;
  stage: CardStage;
  output: AgentRunOutput | null;
  running: boolean;
  cliName: (slug: string) => string;
  sessionId: string | null;
  once: StageAgentChoice;
  onOnceChange: (choice: StageAgentChoice) => void;
};

/** Facts of the run on screen, the agent of the next one, and the branch of the card. */
export function CardInspector({
  projectId,
  cardId,
  stage,
  output,
  running,
  cliName,
  sessionId,
  once,
  onOnceChange,
}: CardInspectorProps) {
  const { t } = useTranslation();
  const [sideChatOpen, setSideChatOpen] = useState(false);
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
          <CardWorkbenchAssistedExit projectId={projectId} cardId={cardId} />
        </div>
      </Pane>
      {sessionId ? (
        <Pane title={t("cardJourney.pane.conversation")}>
          <div className="-mx-3">
            <SessionDurableToolbar
              sessionId={sessionId}
              sideChatOpen={sideChatOpen}
              onToggleSideChat={() => setSideChatOpen((open) => !open)}
            />
          </div>
        </Pane>
      ) : null}
    </>
  );
}
