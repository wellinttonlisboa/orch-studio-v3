import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateRunOwners } from "@/application/useCases/agentRun/invalidateRunOwners";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import type { AgentRequestAnswer } from "@/domain/agentRun/agentRun";

type Answered = { runId: string; itemId: string; answer: AgentRequestAnswer };

/** Answers an agent that waits in the middle of a run. The run itself tells that it went on. */
export function useAnswerAgentRequest(projectId: string, cardId?: string) {
  const { agentRun } = useGateways();
  const client = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ runId, itemId, answer }: Answered) =>
      agentRun.answerRequest(projectId, runId, itemId, answer),
    onSettled: async () => {
      await invalidateRunOwners(client, projectId);
      if (cardId) {
        await invalidateCardSituation(client, projectId, cardId);
      }
    },
  });
}
