import { Link } from "@tanstack/react-router";
import { motion } from "motion/react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { findAgentSessionForCard } from "@/application/useCases/agentSession/findAgentSessionForCard";
import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useTransitionCardJourneyStep } from "@/application/useCases/board/useTransitionCardJourneyStep";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { useCardReconcile } from "@/application/useCases/cardOrchestration/useCardReconcile";
import { useCardAgentQuestions } from "@/application/useCases/flow/useCardAgentQuestions";
import {
  type CardJourneyStep,
  journeyStepToTab,
  nextCardJourneyStep,
  previousCardJourneyStep,
} from "@/domain/board/cardJourneyStep";
import type { CardStatus } from "@/domain/board/cardStatus";
import { deriveCardJourneyAdvanceBlock } from "@/domain/board/deriveCardJourneyAdvanceBlock";
import { JOURNEY_HUMAN_GATES } from "@/domain/board/humanGate";
import { Alert, AlertDescription } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import { StatusPill } from "@/presentation/components/ui/status-pill";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/presentation/components/ui/tooltip";
import { ApprovalsBanner } from "@/presentation/features/approvals/ApprovalsBanner";
import { CardArtifactEditor } from "@/presentation/features/card-journey/CardArtifactEditor";
import { CardJourneyPlanWorkbench } from "@/presentation/features/card-journey/CardJourneyPlanWorkbench";
import { CardJourneyRefineSpecSection } from "@/presentation/features/card-journey/CardJourneyRefineSpecSection";
import { CardJourneyVerificationPanel } from "@/presentation/features/card-journey/CardJourneyVerificationPanel";
import { CardRefinementQaPanel } from "@/presentation/features/card-journey/CardRefinementQaPanel";
import { CardReviewPanel } from "@/presentation/features/card-journey/CardReviewPanel";
import { CardRolloutPanel } from "@/presentation/features/card-journey/CardRolloutPanel";
import { CardWorkbenchAssistedExit } from "@/presentation/features/card-journey/CardWorkbenchAssistedExit";
import { CardWorkbenchDriftBanner } from "@/presentation/features/card-journey/CardWorkbenchDriftBanner";
import { CardWorkbenchGitHeader } from "@/presentation/features/card-journey/CardWorkbenchGitHeader";
import { formatCardJourneyAdvanceBlockHint } from "@/presentation/features/card-journey/cardJourneyAdvanceHint";
import { JourneyStepper } from "@/presentation/features/card-journey/JourneyStepper";
import { LiveExecutionPanel } from "@/presentation/features/card-journey/LiveExecutionPanel";
import { SessionDurableToolbar } from "@/presentation/features/sessions/SessionDurableToolbar";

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
  const journeyQuery = useCardJourney(projectId, cardId);
  const reconcileQuery = useCardReconcile(projectId, cardId);
  const questionsQuery = useCardAgentQuestions(projectId, cardId);
  const approveGate = useApproveCardGate(projectId, cardId);
  const transitionStep = useTransitionCardJourneyStep(projectId, cardId);
  const sessionsQuery = useAgentSessions(projectId);
  const [sideChatOpen, setSideChatOpen] = useState(false);
  const [transitionErrorMessage, setTransitionErrorMessage] = useState<string | null>(null);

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

  const card = journeyQuery.data?.card;
  const journeySteps = journeyQuery.data?.steps ?? [];
  const currentStep = journeyQuery.data?.currentStep ?? "refinement";

  const sessionId = useMemo(() => {
    const sessions = sessionsQuery.data ?? [];
    const matched = findAgentSessionForCard(sessions, cardId, card?.title);
    return matched?.id ?? null;
  }, [sessionsQuery.data, cardId, card?.title]);

  const onStepClick = (step: CardJourneyStep) => {
    setActiveTab(journeyStepToTab(step));
  };

  const nextStep = nextCardJourneyStep(currentStep);
  const previousStep = previousCardJourneyStep(currentStep);

  const pendingGate = reconcileQuery.data?.pendingGate ?? journeyQuery.data?.pendingGate ?? null;
  const nextActivity = reconcileQuery.data?.nextActivity ?? journeyQuery.data?.nextActivity ?? null;

  const openBlockingQuestionCount = useMemo(
    () =>
      (questionsQuery.data ?? []).filter(
        (question) => question.blocking && question.status === "open",
      ).length,
    [questionsQuery.data],
  );

  const advanceGuard = useMemo(() => {
    if (!card) {
      return {
        blocked: true as const,
        reason: { key: "cardJourney.transition.blocked.noNextStep" as const },
      };
    }
    return deriveCardJourneyAdvanceBlock({
      nextStep,
      cardStatus: card.status,
      approvedGates: card.approvedGates,
      pendingGate,
      nextActivity,
      openBlockingQuestionCount,
    });
  }, [card, nextActivity, nextStep, openBlockingQuestionCount, pendingGate]);

  const advanceBlocked = advanceGuard.blocked;
  const advanceHint = advanceBlocked
    ? formatCardJourneyAdvanceBlockHint(t, advanceGuard.reason)
    : null;

  const onAdvanceStep = () => {
    if (!nextStep || advanceBlocked) {
      return;
    }
    setTransitionErrorMessage(null);
    void transitionStep.mutateAsync({ step: nextStep, reopen: false }).catch((error: unknown) => {
      if (error instanceof HttpRequestError) {
        setTransitionErrorMessage(error.serverMessage() ?? t("cardJourney.transition.error"));
        return;
      }
      setTransitionErrorMessage(t("cardJourney.transition.error"));
    });
  };

  const onReopenPreviousStep = () => {
    if (!previousStep) {
      return;
    }
    setTransitionErrorMessage(null);
    void transitionStep.mutateAsync({ step: previousStep, reopen: true });
  };

  if (journeyQuery.isLoading) {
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
      <ApprovalsBanner />

      <motion.div layout className="flex flex-wrap items-start justify-between gap-3">
        <div className="space-y-3 min-w-0 flex-1">
          <Link
            to="/board"
            className="text-xs text-text-secondary underline-offset-4 hover:underline"
          >
            {t("cardJourney.backToBoard")}
          </Link>
          <h1 className="text-xl font-semibold">{card.title}</h1>
          <CardWorkbenchGitHeader projectId={projectId} cardId={cardId} />
          <CardWorkbenchDriftBanner projectId={projectId} cardId={cardId} />
          <div className="flex flex-wrap items-center gap-2">
            <StatusPill status={card.status}>{t(statusI18nKey[card.status])}</StatusPill>
            <span className="font-mono text-xs text-text-muted">{card.id}</span>
          </div>
          <JourneyStepper
            steps={journeySteps}
            currentStep={currentStep}
            onStepClick={onStepClick}
          />
          <div className="flex flex-col gap-2" data-testid="card-journey-transition">
            <div className="flex flex-wrap items-center gap-2">
              <Button
                type="button"
                size="sm"
                variant="outline"
                data-testid="card-journey-reopen"
                disabled={!previousStep || transitionStep.isPending}
                onClick={onReopenPreviousStep}
              >
                {t("cardJourney.transition.reopen")}
              </Button>
              <TooltipProvider delayDuration={200}>
                <Tooltip>
                  <TooltipTrigger asChild>
                    <span className="inline-flex">
                      <Button
                        type="button"
                        size="sm"
                        data-testid="card-journey-advance"
                        disabled={!nextStep || advanceBlocked || transitionStep.isPending}
                        onClick={onAdvanceStep}
                      >
                        {t("cardJourney.transition.advance")}
                      </Button>
                    </span>
                  </TooltipTrigger>
                  {advanceBlocked && advanceHint ? (
                    <TooltipContent data-testid="card-journey-advance-block-hint">
                      {advanceHint}
                    </TooltipContent>
                  ) : null}
                </Tooltip>
              </TooltipProvider>
            </div>
            {advanceBlocked && advanceHint ? (
              <p
                className="text-xs text-text-muted"
                data-testid="card-journey-advance-block-inline"
              >
                {advanceHint}
              </p>
            ) : null}
            {transitionErrorMessage ? (
              <Alert variant="destructive" data-testid="card-journey-transition-error">
                <AlertDescription>{transitionErrorMessage}</AlertDescription>
              </Alert>
            ) : null}
          </div>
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

      <CardWorkbenchAssistedExit projectId={projectId} cardId={cardId} />

      <CardJourneyVerificationPanel
        projectId={projectId}
        cardId={cardId}
        currentStep={currentStep}
      />

      {sessionId ? (
        <SessionDurableToolbar
          sessionId={sessionId}
          sideChatOpen={sideChatOpen}
          onToggleSideChat={() => setSideChatOpen((open) => !open)}
        />
      ) : null}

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
          <div className="space-y-6">
            <CardRefinementQaPanel projectId={projectId} cardId={cardId} cardStatus={card.status} />
            <CardJourneyRefineSpecSection projectId={projectId} cardId={cardId} />
          </div>
        </TabsContent>
        <TabsContent value="plan">
          <CardJourneyPlanWorkbench projectId={projectId} cardId={cardId} />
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
