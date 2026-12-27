import { Check, CircleHelp, Sparkles } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useAnswerCardAgentQuestion } from "@/application/useCases/flow/useAnswerCardAgentQuestion";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import type { AgentQuestion } from "@/domain/flow/flowTypes";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";
import { Spinner } from "@/presentation/components/ui/spinner";
import { AnsweredQuestions } from "@/presentation/features/card-journey/refinement/AnsweredQuestions";
import { QuestionWizard } from "@/presentation/features/card-journey/refinement/QuestionWizard";

type RefinementPanelProps = {
  projectId: string;
  cardId: string;
  questions: AgentQuestion[];
  /** Question on screen, or none to see every answer. */
  currentId: string | null;
  onGoTo: (questionId: string | null) => void;
  running: boolean;
  /** Agent for the next run. */
  once: StageAgentChoice;
  onWatch: () => void;
};

/** The refinement: the agent asks, the person answers, and the agent writes the spec. */
export function RefinementPanel({
  projectId,
  cardId,
  questions,
  currentId,
  onGoTo,
  running,
  once,
  onWatch,
}: RefinementPanelProps) {
  const { t } = useTranslation();
  const answer = useAnswerCardAgentQuestion(projectId, cardId);
  const startRun = useStartCardRun(projectId, cardId);
  const open = questions.filter((question) => question.status === "open");
  const run = () => startRun.mutate({ ...once, stage: "specify" });

  const onAnswer = (questionId: string, text: string) => {
    answer.mutate(
      { questionId, answer: text },
      {
        onSuccess: () => {
          const place = questions.findIndex((question) => question.id === questionId);
          // The next one without an answer, from here on and then from the beginning.
          const next = [...questions.slice(place + 1), ...questions.slice(0, place)];
          onGoTo(next.find((question) => question.status === "open")?.id ?? null);
        },
      },
    );
  };

  const runButton = (label: string) => (
    <Button
      size="sm"
      data-testid="refinement-run-agent"
      disabled={running || startRun.isPending}
      onClick={run}
    >
      {t(label)}
    </Button>
  );

  return (
    <div
      className="mx-auto w-full max-w-[720px] space-y-3.5 py-1.5"
      data-testid="card-refinement-qa"
    >
      {running ? (
        <Notice
          icon={Sparkles}
          tone="neutral"
          role="status"
          title={
            <span className="flex items-center gap-2">
              <Spinner />
              {t("cardJourney.refinement.runningTitle")}
            </span>
          }
          actions={
            <Button size="sm" variant="outline" onClick={onWatch}>
              {t("cardJourney.refinement.watch")}
            </Button>
          }
        >
          {t("cardJourney.refinement.runningText")}
        </Notice>
      ) : questions.length === 0 ? (
        <Notice
          icon={Sparkles}
          tone="next"
          title={t("cardJourney.refinement.startTitle")}
          actions={runButton("cardJourney.refinement.generateQuestions")}
        >
          {t("cardJourney.refinement.startText")}
        </Notice>
      ) : open.length > 0 ? (
        <Notice
          icon={CircleHelp}
          tone="you"
          title={t("cardJourney.refinement.openTitle", { count: open.length })}
        >
          {t("cardJourney.refinement.openText")}
        </Notice>
      ) : (
        <Notice
          icon={Check}
          tone="next"
          title={t("cardJourney.refinement.allAnswered")}
          actions={runButton("cardJourney.refinement.synthesizeSpec")}
        >
          {t("cardJourney.refinement.allAnsweredText")}
        </Notice>
      )}
      {currentId ? (
        <QuestionWizard
          questions={questions}
          currentId={currentId}
          saving={answer.isPending}
          onGoTo={onGoTo}
          onAnswer={onAnswer}
        />
      ) : questions.length > 0 ? (
        <AnsweredQuestions questions={questions} onChange={onGoTo} />
      ) : null}
    </div>
  );
}
