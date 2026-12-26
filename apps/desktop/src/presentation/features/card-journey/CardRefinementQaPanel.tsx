import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useAnswerCardAgentQuestion } from "@/application/useCases/flow/useAnswerCardAgentQuestion";
import { useCardAgentQuestions } from "@/application/useCases/flow/useCardAgentQuestions";
import { NO_CHOICE, type StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { SpecKitArtifactEditor } from "@/presentation/features/card-journey/SpecKitArtifactEditor";
import { StageRunAgent } from "@/presentation/features/card-journey/StageRunAgent";

type CardRefinementQaPanelProps = {
  projectId: string;
  cardId: string;
};

export function CardRefinementQaPanel({ projectId, cardId }: CardRefinementQaPanelProps) {
  const { t } = useTranslation();
  const questionsQuery = useCardAgentQuestions(projectId, cardId);
  const answerQuestion = useAnswerCardAgentQuestion(projectId, cardId);
  const startRun = useStartCardRun(projectId, cardId);
  const liveRun = useCardLiveRun(projectId, cardId);
  const [once, setOnce] = useState<StageAgentChoice>(NO_CHOICE);
  const [draftAnswers, setDraftAnswers] = useState<Record<string, string>>({});

  const openQuestions = (questionsQuery.data ?? []).filter((q) => q.status === "open");
  const answeredQuestions = (questionsQuery.data ?? []).filter((q) => q.status === "answered");
  const running = liveRun.data?.status === "running";

  const allAnswered = openQuestions.length === 0 && answeredQuestions.length > 0;

  return (
    <section className="space-y-4" data-testid="card-refinement-qa">
      <div className="flex flex-wrap items-end gap-2">
        <StageRunAgent projectId={projectId} stage="specify" choice={once} onChange={setOnce} />
        <Button
          type="button"
          size="sm"
          data-testid="refinement-run-agent"
          disabled={running || startRun.isPending}
          onClick={() => startRun.mutate({ ...once, stage: "specify" })}
        >
          {allAnswered && answeredQuestions.length > 0
            ? t("cardJourney.refinement.synthesizeSpec")
            : t("cardJourney.refinement.generateQuestions")}
        </Button>
      </div>

      {openQuestions.length > 0 ? (
        <div className="space-y-3 rounded-md border border-border bg-muted/20 p-3">
          <p className="text-sm font-medium">{t("cardJourney.refinement.questionsTitle")}</p>
          {openQuestions.map((question) => (
            <div
              key={question.id}
              className="space-y-2 rounded border border-border/60 bg-background p-3"
              data-testid="refinement-question"
            >
              <p className="text-sm">{question.prompt}</p>
              {question.choices.length > 0 ? (
                <div className="flex flex-wrap gap-2">
                  {question.choices.map((choice) => (
                    <Badge
                      key={choice.id}
                      variant="outline"
                      className="cursor-pointer"
                      data-testid={`refinement-option-${choice.id}`}
                      onClick={() => {
                        setDraftAnswers((prev) => ({ ...prev, [question.id]: choice.label }));
                      }}
                    >
                      {choice.label}
                    </Badge>
                  ))}
                </div>
              ) : null}
              <div className="flex flex-wrap gap-2">
                <Input
                  className="h-8 min-w-[12rem] flex-1 text-sm"
                  value={draftAnswers[question.id] ?? ""}
                  placeholder={t("cardJourney.refinement.answerPlaceholder")}
                  onChange={(event) =>
                    setDraftAnswers((prev) => ({ ...prev, [question.id]: event.target.value }))
                  }
                />
                <Button
                  type="button"
                  size="sm"
                  data-testid="refinement-submit-answer"
                  disabled={
                    answerQuestion.isPending ||
                    (draftAnswers[question.id] ?? "").trim().length === 0
                  }
                  onClick={() => {
                    const answer = (draftAnswers[question.id] ?? "").trim();
                    if (!answer) {
                      return;
                    }
                    void answerQuestion.mutateAsync({ questionId: question.id, answer });
                  }}
                >
                  {t("cardJourney.refinement.submitAnswer")}
                </Button>
              </div>
            </div>
          ))}
        </div>
      ) : null}

      {allAnswered ? (
        <p className="text-xs text-text-secondary">{t("cardJourney.refinement.allAnswered")}</p>
      ) : null}

      <SpecKitArtifactEditor
        projectId={projectId}
        cardId={cardId}
        relativePath="spec.md"
        testId="refinement-spec-editor"
      />
    </section>
  );
}
