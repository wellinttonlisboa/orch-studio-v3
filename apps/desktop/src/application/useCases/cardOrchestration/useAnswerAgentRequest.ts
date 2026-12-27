import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import type { AgentRequestAnswer } from "@/domain/board/agentRun";

type Answered = { runId: string; itemId: string; answer: AgentRequestAnswer };

/** Answers an agent that waits in the middle of a run. The run itself tells that it went on. */
export function useAnswerAgentRequest(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ runId, itemId, answer }: Answered) =>
      cardOrchestration.answerRequest(projectId, cardId, runId, itemId, answer),
    onSettled: () => invalidateCardSituation(queryClient, projectId, cardId),
  });
}
