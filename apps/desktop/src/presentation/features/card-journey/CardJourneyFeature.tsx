import { Link } from "@tanstack/react-router";
import {
  Bot,
  CircleHelp,
  Clock3,
  DraftingCompass,
  FileDiff,
  FileText,
  Flag,
  FolderTree,
  Info,
  Link2,
  ListChecks,
  Rocket,
  ScanSearch,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { StartCardRunInput } from "@/application/ports/cardOrchestrationGateway";
import { useAnswerAgentRequest } from "@/application/useCases/agentRun/useAnswerAgentRequest";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useTransitionCardStage } from "@/application/useCases/board/useTransitionCardStage";
import { useApproveCardGate } from "@/application/useCases/cardOrchestration/useApproveCardGate";
import { useCardChecks } from "@/application/useCases/cardOrchestration/useCardChecks";
import { useCardReconcile } from "@/application/useCases/cardOrchestration/useCardReconcile";
import { useCardRunView } from "@/application/useCases/cardOrchestration/useCardRunView";
import { useRefreshAfterRun } from "@/application/useCases/cardOrchestration/useRefreshAfterRun";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useStopCardRun } from "@/application/useCases/cardOrchestration/useStopCardRun";
import { useCardAgentQuestions } from "@/application/useCases/flow/useCardAgentQuestions";
import { useCardWorktreeSpec } from "@/application/useCases/worktree/useCardWorktreeSpec";
import { NO_CHOICE, type StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import { type AgentRequestAnswer, waitsForPerson } from "@/domain/agentRun/agentRun";
import { changedFiles, planSteps } from "@/domain/agentRun/agentRunTimeline";
import { openQuestions, type SpecCheck } from "@/domain/board/cardChecks";
import { nextCardStage, previousCardStage, stageToTab } from "@/domain/board/cardStage";
import { deriveCardJourneyAdvanceBlock } from "@/domain/board/deriveCardJourneyAdvanceBlock";
import { documentGate, gateNameKey } from "@/domain/board/humanGate";
import { RunPlanPane } from "@/presentation/components/agent-run/RunPlanPane";
import { RunTimeline } from "@/presentation/components/agent-run/RunTimeline";
import { ChangesTab } from "@/presentation/components/side-panel/ChangesTab";
import { FilesTab } from "@/presentation/components/side-panel/FilesTab";
import { SidePanel } from "@/presentation/components/side-panel/SidePanel";
import { SubagentsTab } from "@/presentation/components/side-panel/SubagentsTab";
import { useShowInSidePanel } from "@/presentation/components/side-panel/useShowInSidePanel";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { Spinner } from "@/presentation/components/ui/spinner";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { CardBottomTabs } from "@/presentation/features/card-journey/CardBottomTabs";
import { CardGatesPane } from "@/presentation/features/card-journey/CardGatesPane";
import { CardHeader } from "@/presentation/features/card-journey/CardHeader";
import { CardInspector } from "@/presentation/features/card-journey/CardInspector";
import { CardIssueChange } from "@/presentation/features/card-journey/CardIssueChange";
import { CardLinks } from "@/presentation/features/card-journey/CardLinks";
import { CardRolloutPanel } from "@/presentation/features/card-journey/CardRolloutPanel";
import { formatCardJourneyAdvanceBlockHint } from "@/presentation/features/card-journey/cardJourneyAdvanceHint";
import { ChecklistBox } from "@/presentation/features/card-journey/checks/ChecklistBox";
import { CheckReportBox } from "@/presentation/features/card-journey/checks/CheckReportBox";
import { OpenChecklistDialog } from "@/presentation/features/card-journey/checks/OpenChecklistDialog";
import type { CheckRuns } from "@/presentation/features/card-journey/checks/RunCheckButton";
import { PlanDocuments } from "@/presentation/features/card-journey/documents/PlanDocuments";
import { SpecDocuments } from "@/presentation/features/card-journey/documents/SpecDocuments";
import { QuestionsPane } from "@/presentation/features/card-journey/refinement/QuestionsPane";
import { RefinementPanel } from "@/presentation/features/card-journey/refinement/RefinementPanel";
import { ReviewPanel } from "@/presentation/features/card-journey/review/ReviewPanel";
import { TasksPanel } from "@/presentation/features/card-journey/tasks/TasksPanel";
import { useCardLinkCount } from "@/presentation/features/card-journey/useCardLinkCount";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { useWorkbenchStore } from "@/stores/workbenchStore";

const TABS = [
  { id: "refine", icon: CircleHelp },
  { id: "spec", icon: FileText },
  { id: "plan", icon: DraftingCompass },
  { id: "tasks", icon: ListChecks },
  { id: "live", icon: Bot },
  { id: "review", icon: ScanSearch },
  { id: "rollout", icon: Rocket },
] as const;

type TabId = (typeof TABS)[number]["id"];

function knownTab(raw: string | undefined): TabId | null {
  return TABS.find((tab) => tab.id === raw)?.id ?? null;
}

type CardJourneyFeatureProps = {
  projectId: string;
  cardId: string;
  journeyTab?: string;
};

/** The place to work on a card: its documents, its agent, and what the agent does. */
export function CardJourneyFeature({ projectId, cardId, journeyTab }: CardJourneyFeatureProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const journeyQuery = useCardJourney(projectId, cardId);
  const reconcile = useCardReconcile(projectId, cardId).data;
  const questionsQuery = useCardAgentQuestions(projectId, cardId);
  const view = useCardRunView(projectId, cardId);
  useRefreshAfterRun(projectId, cardId);
  const startRun = useStartCardRun(projectId, cardId);
  const stopRun = useStopCardRun(projectId, cardId);
  const answerRequest = useAnswerAgentRequest(projectId, cardId);
  const transitionStage = useTransitionCardStage(projectId, cardId);
  const approveGate = useApproveCardGate(projectId, cardId);

  const showBottom = useWorkbenchStore((s) => s.showBottom);
  const showSide = useShowInSidePanel("card");

  const [pickedTab, setPickedTab] = useState<TabId | null>(() => knownTab(journeyTab));
  const [openPath, setOpenPath] = useState<string | null>(null);
  const [once, setOnce] = useState<StageAgentChoice>(NO_CHOICE);
  const [eachTask, setEachTask] = useState(false);
  // `null` shows every answer; without a choice the first open question comes.
  const [pickedQuestion, setPickedQuestion] = useState<string | null | undefined>();
  const [check, setCheck] = useState<SpecCheck | null>(null);
  const [wantsCode, setWantsCode] = useState<StartCardRunInput | null>(null);
  const [transitionError, setTransitionError] = useState<string | null>(null);

  useEffect(() => {
    const tab = knownTab(journeyTab);
    if (tab) {
      setPickedTab(tab);
    }
  }, [journeyTab]);

  const card = journeyQuery.data?.card;
  const { output, running } = view;
  const files = useMemo(() => changedFiles(output?.items ?? []), [output?.items]);
  const waits = running && (output?.items.some(waitsForPerson) ?? false);
  const steps = useMemo(() => planSteps(output?.items ?? []), [output?.items]);
  const checklist = useCardChecks(projectId, cardId).data?.checklist ?? [];
  const worktree = useCardWorktreeSpec(projectId, cardId).data;
  const cliName = useCliName();
  const links = useCardLinkCount(projectId, cardId);
  const questions = useMemo(
    () => (questionsQuery.data ?? []).filter((question) => question.status !== "dismissed"),
    [questionsQuery.data],
  );

  if (journeyQuery.isLoading) {
    return <p className="p-4 text-sm">{t("state.loading")}</p>;
  }
  if (!card) {
    return (
      <div className="space-y-2 p-4">
        <p className="text-sm text-destructive">{t("cardJourney.notFound")}</p>
        <Link to="/board" className="text-sm text-primary underline-offset-4 hover:underline">
          {t("cardJourney.backToBoard")}
        </Link>
      </div>
    );
  }

  const open = questions.filter((question) => question.status === "open");
  const known = questions.some((question) => question.id === pickedQuestion);
  const currentQuestion =
    known || (pickedQuestion === null && open.length === 0)
      ? (pickedQuestion ?? null)
      : (open[0]?.id ?? null);

  const tab: TabId = pickedTab ?? stageToTab(card.stage);
  const nextStage = nextCardStage(card.stage);
  const previousStage = previousCardStage(card.stage);
  const pendingGate = reconcile?.pendingGate ?? journeyQuery.data?.pendingGate ?? null;
  const waitingGate = running ? null : documentGate(pendingGate);
  const guard = deriveCardJourneyAdvanceBlock({
    stage: card.stage,
    nextStage,
    pendingGate,
    nextActivity: reconcile?.nextActivity ?? journeyQuery.data?.nextActivity ?? null,
    openBlockingQuestionCount: open.filter((question) => question.blocking).length,
  });
  const advanceHint = guard.blocked
    ? formatCardJourneyAdvanceBlockHint(t, guard.reason, card.cardSize)
    : null;

  const ranBefore = view.runs.some((own) => own.run.stage === card.stage);
  const goTo = (stage: typeof nextStage) => {
    if (!stage) {
      return;
    }
    setTransitionError(null);
    transitionStage
      .mutateAsync(stage)
      .then(() => setPickedTab(stageToTab(stage)))
      .catch((error: unknown) => {
        setTransitionError(errorText(error, "cardJourney.transition.error"));
      });
  };
  const start = (choice: StartCardRunInput) => {
    const apart = eachTask && (choice.stage ?? card.stage) === "implement";
    startRun.mutate(apart ? { ...choice, eachTask } : choice, {
      onSuccess: () => setPickedTab("live"),
    });
  };
  const run = (choice: StartCardRunInput = once) => {
    const begins = (choice.stage ?? card.stage) === "implement" && !ranBefore;
    if (begins && openQuestions(checklist) > 0) {
      setWantsCode(choice);
    } else {
      start(choice);
    }
  };
  const checkRuns: CheckRuns = {
    busy: running || startRun.isPending,
    current: running || startRun.isPending ? check : null,
    run: (next) => {
      setCheck(next);
      startRun.mutate({ ...once, check: next });
    },
  };

  const sendAnswer = (itemId: string, answer: AgentRequestAnswer) => {
    if (output) {
      answerRequest.mutate({ runId: output.run.id, itemId, answer });
    }
  };

  const nextStep =
    open.length > 0 ? (
      <Notice
        icon={CircleHelp}
        tone="you"
        className="mt-2"
        title={t("cardJourney.refinement.openTitle", { count: open.length })}
        actions={
          <Button size="sm" onClick={() => setPickedTab("refine")}>
            {t("cardJourney.refinement.answerNow")}
          </Button>
        }
      >
        {t("cardJourney.refinement.openText")}
      </Notice>
    ) : (
      <Notice
        icon={Flag}
        tone="next"
        className="mt-2"
        title={
          nextStage
            ? t("cardJourney.next.title", { stage: t(`cardStage.${nextStage}`) })
            : t("cardJourney.next.last")
        }
        actions={
          <>
            {files[0] ? (
              <Button
                size="sm"
                variant="outline"
                onClick={() => {
                  setOpenPath(files[0]?.path ?? null);
                  showSide("changes");
                }}
              >
                {t("cardJourney.next.showChanges")}
              </Button>
            ) : null}
            {nextStage && !guard.blocked ? (
              <Button
                size="sm"
                disabled={transitionStage.isPending}
                onClick={() => goTo(nextStage)}
              >
                {t("cardJourney.next.go", { stage: t(`cardStage.${nextStage}`) })}
              </Button>
            ) : null}
          </>
        }
      >
        {advanceHint}
      </Notice>
    );

  const page = "min-h-0 overflow-y-auto p-3.5";
  return (
    <div
      className="flex h-full min-h-0 min-w-0 flex-col overflow-auto"
      data-testid="card-journey"
      data-workbench
    >
      <CardHeader
        projectId={projectId}
        card={card}
        output={output}
        running={running}
        ranBefore={ranBefore}
        busy={startRun.isPending || stopRun.isPending}
        onRun={() => run()}
        onStop={() => stopRun.mutate()}
        onAnswer={waits && tab !== "live" ? () => setPickedTab("live") : undefined}
        onStageClick={(stage) => setPickedTab(stageToTab(stage))}
        approval={
          waitingGate
            ? {
                label: t("cardJourney.gate.approveNamed", {
                  gate: t(gateNameKey(waitingGate, card.cardSize)),
                }),
                pending: approveGate.isPending,
                onApprove: () =>
                  approveGate.mutate(waitingGate, { onSuccess: () => setPickedTab(null) }),
              }
            : undefined
        }
        transition={{
          pending: transitionStage.isPending,
          canReopen: previousStage !== null,
          canAdvance: nextStage !== null && !guard.blocked,
          hint: advanceHint,
          error: transitionError,
          onReopen: () => goTo(previousStage),
          onAdvance: () => goTo(nextStage),
        }}
      />
      {wantsCode ? (
        <OpenChecklistDialog
          count={openQuestions(checklist)}
          onSeeList={() => {
            setWantsCode(null);
            setPickedTab("plan");
          }}
          onGoOn={() => {
            setWantsCode(null);
            start(wantsCode);
          }}
          onClose={() => setWantsCode(null)}
        />
      ) : null}
      <CardIssueChange projectId={projectId} cardId={cardId} />
      <div className="flex min-h-0 flex-1">
        <aside
          aria-label={t("cardJourney.pane.explorer")}
          className="w-[250px] min-w-0 max-w-[28%] shrink overflow-y-auto border-r border-border-hairline bg-surface-docked/70"
        >
          {tab === "refine" || tab === "spec" ? (
            <QuestionsPane
              questions={questions}
              currentId={tab === "refine" ? currentQuestion : null}
              onGoTo={(questionId) => {
                setPickedQuestion(questionId);
                setPickedTab("refine");
              }}
            />
          ) : null}
          <RunPlanPane steps={steps} />
          <CardGatesPane
            projectId={projectId}
            cardId={cardId}
            size={card.cardSize}
            approved={card.approvedGates}
            pending={pendingGate}
          />
        </aside>
        <div className="flex min-w-0 flex-1 flex-col">
          <Tabs
            value={tab}
            onValueChange={(next) => setPickedTab(next as TabId)}
            className="min-h-0 flex-1 gap-0"
            data-testid="card-journey-tabs"
          >
            <TabsList variant="editor" aria-label={t("cardJourney.tabs.label")}>
              {TABS.map(({ id, icon: Icon }) => (
                <TabsTrigger key={id} value={id} data-testid={`card-journey-tab-${id}`}>
                  {id === "live" && waits ? (
                    <Clock3 className="text-status-amber" aria-hidden />
                  ) : id === "live" && running ? (
                    <Spinner />
                  ) : (
                    <Icon aria-hidden />
                  )}
                  {t(`cardJourney.tabs.${id}`)}
                </TabsTrigger>
              ))}
            </TabsList>
            <div className="flex min-h-0 flex-1">
              <div className="flex min-w-0 flex-1 flex-col bg-surface-canvas">
                <TabsContent value="refine" className={page}>
                  <RefinementPanel
                    projectId={projectId}
                    cardId={cardId}
                    questions={questions}
                    currentId={currentQuestion}
                    onGoTo={setPickedQuestion}
                    running={running}
                    once={once}
                    onWatch={() => setPickedTab("live")}
                  />
                </TabsContent>
                <TabsContent value="spec" className={page}>
                  <SpecDocuments
                    projectId={projectId}
                    cardId={cardId}
                    title={card.title}
                    description={card.description}
                  />
                </TabsContent>
                <TabsContent value="plan" className={page}>
                  {reconcile?.hasPlan ? (
                    <div className="mb-4">
                      <ChecklistBox
                        projectId={projectId}
                        cardId={cardId}
                        runs={checkRuns}
                        onSolve={() => setPickedTab("spec")}
                      />
                    </div>
                  ) : null}
                  <PlanDocuments projectId={projectId} cardId={cardId} size={card.cardSize} />
                </TabsContent>
                <TabsContent value="tasks" className={page}>
                  {reconcile?.hasTasks ? (
                    <div className="mb-4">
                      <CheckReportBox
                        projectId={projectId}
                        cardId={cardId}
                        check="analyze"
                        runs={checkRuns}
                        onGoTo={(stage) => setPickedTab(stageToTab(stage))}
                      />
                    </div>
                  ) : null}
                  <TasksPanel projectId={projectId} cardId={cardId} />
                </TabsContent>
                <TabsContent
                  value="live"
                  className={page}
                  data-run-scroll
                  data-testid="live-execution-panel"
                >
                  {card.stage === "implement" && ranBefore ? (
                    <div className="mb-4">
                      <CheckReportBox
                        projectId={projectId}
                        cardId={cardId}
                        check="converge"
                        runs={checkRuns}
                        onGoTo={(stage) => setPickedTab(stageToTab(stage))}
                      />
                    </div>
                  ) : null}
                  <RunTimeline
                    // Each run is read from its own beginning.
                    key={view.shownId}
                    output={output}
                    loading={view.loading}
                    cliName={cliName(output?.run.providerSlug ?? "")}
                    onShowRaw={() => showBottom({ type: "page", id: "raw" })}
                    answer={{ busy: answerRequest.isPending, send: sendAnswer }}
                    nextStep={nextStep}
                    goOn={
                      // An older run, or one of another stage, has nothing to go on with.
                      !running &&
                      output?.run.stage === card.stage &&
                      output.run.id === view.runs[0]?.run.id
                        ? {
                            projectId,
                            busy: startRun.isPending,
                            with: (providerSlug) => run({ ...once, providerSlug }),
                          }
                        : undefined
                    }
                  />
                </TabsContent>
                <TabsContent value="review" className={page}>
                  <ReviewPanel
                    projectId={projectId}
                    cardId={cardId}
                    runs={view.runs}
                    running={running || startRun.isPending}
                    once={once}
                    onOnceChange={setOnce}
                    onReview={() => run({ ...once, stage: "review" })}
                    onFixing={() => setPickedTab("live")}
                  />
                </TabsContent>
                <TabsContent value="rollout" className={page}>
                  <CardRolloutPanel projectId={projectId} cardId={cardId} />
                </TabsContent>
              </div>
              <SidePanel
                screen="card"
                tabs={[
                  {
                    id: "details",
                    icon: Info,
                    label: t("sidePanel.details"),
                    content: () => (
                      <CardInspector
                        projectId={projectId}
                        card={card}
                        output={output}
                        running={running}
                        cliName={cliName}
                        once={once}
                        onOnceChange={setOnce}
                        eachTask={eachTask}
                        onEachTaskChange={setEachTask}
                      />
                    ),
                  },
                  {
                    id: "changes",
                    icon: FileDiff,
                    label: t("cardJourney.pane.changes"),
                    count: files.length,
                    content: () => (
                      <ChangesTab files={files} openPath={openPath} onOpen={setOpenPath} />
                    ),
                  },
                  {
                    id: "links",
                    icon: Link2,
                    label: t("sidePanel.links"),
                    count: links,
                    content: () => <CardLinks projectId={projectId} cardId={cardId} />,
                  },
                  {
                    id: "files",
                    icon: FolderTree,
                    label: t("sidePanel.files"),
                    text: t("sidePanel.filesOfCardText"),
                    content: () => (
                      <FilesTab
                        projectId={projectId}
                        root={worktree?.materialized ? worktree.worktreePath : undefined}
                      />
                    ),
                  },
                  {
                    id: "subagents",
                    icon: Bot,
                    label: t("sidePanel.subagents"),
                    text: t("sidePanel.subagentsText"),
                    content: () => <SubagentsTab items={output?.items ?? []} />,
                  },
                ]}
              />
            </div>
          </Tabs>
          <CardBottomTabs
            projectId={projectId}
            cardId={cardId}
            stage={card.stage}
            view={view}
            cliName={cliName}
          />
        </div>
      </div>
    </div>
  );
}
