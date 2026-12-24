import { Link } from "@tanstack/react-router";
import { motion } from "motion/react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { useCardReconcile } from "@/application/useCases/cardOrchestration/useCardReconcile";
import type { BoardCard } from "@/domain/board/card";
import type { CardPhase } from "@/domain/board/cardPhase";
import type { CardStatus } from "@/domain/board/cardStatus";
import { JOURNEY_HUMAN_GATES } from "@/domain/board/humanGate";
import { Button } from "@/presentation/components/ui/button";
import { StatusPill } from "@/presentation/components/ui/status-pill";
import { StepBar } from "@/presentation/components/ui/step-bar";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { CardArtifactEditor } from "@/presentation/features/card-journey/CardArtifactEditor";
import { CardReviewPanel } from "@/presentation/features/card-journey/CardReviewPanel";
import { CardRolloutPanel } from "@/presentation/features/card-journey/CardRolloutPanel";
import { LiveExecutionPanel } from "@/presentation/features/card-journey/LiveExecutionPanel";

const statusI18nKey: Record<CardStatus, string> = {
  with_agent: "board.status.withAgent",
  with_you: "board.status.withYou",
  waiting: "board.status.waiting",
  staging: "board.status.staging",
  done: "board.status.done",
};

const JOURNEY_TABS = ["refine", "plan", "prompts", "live", "review", "rollout"] as const;

type CardJourneyFeatureProps = {
  projectId: string;
  cardId: string;
  journeyTab?: string;
};

export function CardJourneyFeature({ projectId, cardId, journeyTab }: CardJourneyFeatureProps) {
  const { t } = useTranslation();
  const [activeTab, setActiveTab] = useState<string>(() => {
    if (journeyTab && JOURNEY_TABS.includes(journeyTab as (typeof JOURNEY_TABS)[number])) {
      return journeyTab;
    }
    return "refine";
  });
  useEffect(() => {
    if (journeyTab && JOURNEY_TABS.includes(journeyTab as (typeof JOURNEY_TABS)[number])) {
      setActiveTab(journeyTab);
    }
  }, [journeyTab]);
  const boardQuery = useBoard(projectId);
  const reconcileQuery = useCardReconcile(projectId, cardId);
  const approveGate = useApproveCardGate(projectId, cardId);

  const card: BoardCard | undefined = boardQuery.data?.cards.find((item) => item.id === cardId);
  const phaseLabel = (phase: CardPhase) => t(`board.card.phase.${phase}`);

  if (boardQuery.isLoading) {
    return <p className="text-sm">{t("state.loading")}</p>;
  }

  if (!card) {
    return (
      <div className="space-y-2">
        <p className="text-sm text-destructive">{t("cardJourney.notFound")}</p>
        <Link to="/board" className="text-sm text-primary underline-offset-4 hover:underline">
          {t("cardJourney.backToBoard")}
        </Link>
      </div>
    );
  }

  return (
    <div className="space-y-6" data-testid="card-journey">
      <motion.div layout className="flex flex-wrap items-start justify-between gap-3">
        <div className="space-y-2">
          <Link
            to="/board"
            className="text-xs text-text-secondary underline-offset-4 hover:underline"
          >
            {t("cardJourney.backToBoard")}
          </Link>
          <h1 className="text-xl font-semibold">{card.title}</h1>
          <div className="flex flex-wrap items-center gap-2">
            <StatusPill status={card.status}>{t(statusI18nKey[card.status])}</StatusPill>
            <span className="font-mono text-xs text-text-muted">{card.id}</span>
          </div>
          <StepBar
            currentPhase={card.phase}
            activePhases={card.activePhases}
            phaseLabel={phaseLabel}
          />
        </div>
        <motion.div layout className="flex flex-wrap gap-2" data-testid="card-journey-gates">
          {JOURNEY_HUMAN_GATES.map((gate, index) => {
            const approved = card.approvedGates.includes(gate);
            const pending = reconcileQuery.data?.pendingGate === gate;
            return (
              <Button
                key={gate}
                type="button"
                size="sm"
                variant={approved ? "secondary" : pending ? "default" : "outline"}
                disabled={approved || approveGate.isPending}
                data-testid={`card-gate-${index + 1}`}
                onClick={() => void approveGate.mutateAsync(gate)}
              >
                {t("cardJourney.gate.label", { number: index + 1 })}
                {approved ? ` · ${t("cardJourney.gate.approved")}` : ""}
              </Button>
            );
          })}
        </motion.div>
      </motion.div>

      <Tabs value={activeTab} onValueChange={setActiveTab} data-testid="card-journey-tabs">
        <TabsList>
          <TabsTrigger value="refine">{t("cardJourney.tabs.refine")}</TabsTrigger>
          <TabsTrigger value="plan">{t("cardJourney.tabs.plan")}</TabsTrigger>
          <TabsTrigger value="prompts">{t("cardJourney.tabs.prompts")}</TabsTrigger>
          <TabsTrigger value="live" data-testid="card-journey-tab-live">
            {t("cardJourney.tabs.live")}
          </TabsTrigger>
          <TabsTrigger value="review">{t("cardJourney.tabs.review")}</TabsTrigger>
          <TabsTrigger value="rollout">{t("cardJourney.tabs.rollout")}</TabsTrigger>
        </TabsList>
        <TabsContent value="refine">
          <CardArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="spec.md"
            testId="card-artifact-spec"
          />
        </TabsContent>
        <TabsContent value="plan" className="space-y-4">
          <CardArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="plan.md"
            testId="card-artifact-plan"
          />
          <CardArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="tasks.md"
            testId="card-artifact-tasks"
          />
        </TabsContent>
        <TabsContent value="prompts">
          <CardArtifactEditor
            projectId={projectId}
            cardId={cardId}
            relativePath="prompts/phase.md"
            testId="card-artifact-prompts"
          />
        </TabsContent>
        <TabsContent value="live">
          <LiveExecutionPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
        <TabsContent value="review">
          <CardReviewPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
        <TabsContent value="rollout">
          <CardRolloutPanel projectId={projectId} cardId={cardId} />
        </TabsContent>
      </Tabs>
    </div>
  );
}
