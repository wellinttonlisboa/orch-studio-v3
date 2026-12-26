import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/app/composition";
import { useCardLiveRun } from "@/application/useCases/cardOrchestration/useCardLiveRun";
import { useStartCardRun } from "@/application/useCases/cardOrchestration/useStartCardRun";
import { useUnstickCardRun } from "@/application/useCases/cardOrchestration/useUnstickCardRun";
import { useAnswerCardAgentQuestion } from "@/application/useCases/flow/useAnswerCardAgentQuestion";
import { useCardAgentQuestions } from "@/application/useCases/flow/useCardAgentQuestions";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import type { CardStatus } from "@/domain/board/cardStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { SpecKitArtifactEditor } from "@/presentation/features/card-journey/SpecKitArtifactEditor";

type CardRefinementQaPanelProps = {
  projectId: string;
  cardId: string;
  cardStatus: CardStatus;
};

export function CardRefinementQaPanel({
  projectId,
  cardId,
  cardStatus,
}: CardRefinementQaPanelProps) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const { flow, board, specKit } = useGateways();
  const questionsQuery = useCardAgentQuestions(projectId, cardId);
  const answerQuestion = useAnswerCardAgentQuestion(projectId, cardId);
  const startRun = useStartCardRun(projectId, cardId);
  const unstickRun = useUnstickCardRun(projectId, cardId);
  const liveRun = useCardLiveRun(projectId, cardId);
  const agentsQuery = useDetectedAgents();
  const [providerSlug, setProviderSlug] = useState("");
  const [draftAnswers, setDraftAnswers] = useState<Record<string, string>>({});
  const wasRunningRef = useRef(false);

  const installedAgents = (agentsQuery.data?.agents ?? []).filter((agent) => agent.installed);
  const selectedProvider = providerSlug || installedAgents[0]?.kind || "";
  const openQuestions = (questionsQuery.data ?? []).filter((q) => q.status === "open");
  const answeredQuestions = (questionsQuery.data ?? []).filter((q) => q.status === "answered");
  const running = liveRun.data?.status === "running";
  const stuckWithAgent = cardStatus === "with_agent" && !running && !liveRun.data;

  const allAnswered = openQuestions.length === 0 && answeredQuestions.length > 0;

  useEffect(() => {
    const isRunning = liveRun.data?.status === "running";
    if (wasRunningRef.current && !isRunning) {
      void queryClient.invalidateQueries({
        queryKey: ["flow", "questions", projectId, cardId, flow.kind],
      });
      void queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
      void queryClient.invalidateQueries({
        queryKey: ["cardJourney", projectId, cardId],
      });
      void queryClient.invalidateQueries({
        queryKey: specKitQueryKeys.artifact(projectId, cardId, "spec.md", specKit.kind),
      });
    }
    wasRunningRef.current = Boolean(isRunning);
  }, [liveRun.data?.status, projectId, cardId, queryClient, flow.kind, board.kind, specKit.kind]);

  return (
    <section className="space-y-4" data-testid="card-refinement-qa">
      <div className="flex flex-wrap items-end gap-2">
        <div className="min-w-[10rem] flex-1">
          <span className="text-xs text-text-secondary">
            {t("cardJourney.refinement.provider")}
          </span>
          <Select value={selectedProvider} onValueChange={setProviderSlug}>
            <SelectTrigger size="sm" aria-label={t("cardJourney.refinement.provider")}>
              <SelectValue placeholder={t("cardJourney.refinement.providerPlaceholder")} />
            </SelectTrigger>
            <SelectContent>
              {installedAgents.map((agent) => (
                <SelectItem key={agent.kind} value={agent.kind}>
                  {agent.displayName}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <Button
          type="button"
          size="sm"
          data-testid="refinement-run-agent"
          disabled={!selectedProvider || running || startRun.isPending}
          onClick={() =>
            void startRun.mutateAsync({
              providerSlug: selectedProvider,
              phase: "specify",
            })
          }
        >
          {allAnswered && answeredQuestions.length > 0
            ? t("cardJourney.refinement.synthesizeSpec")
            : t("cardJourney.refinement.generateQuestions")}
        </Button>
        {stuckWithAgent ? (
          <Button
            type="button"
            size="sm"
            variant="outline"
            data-testid="refinement-unstick-run"
            disabled={unstickRun.isPending}
            onClick={() => void unstickRun.mutateAsync()}
          >
            {t("cardJourney.refinement.unstickRun")}
          </Button>
        ) : null}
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
