import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import type { AgentRequest } from "@/domain/mergeRequest/mergeRequest";

type Ask = { number: number; cardId: string; request: AgentRequest };

/** Starts the agent of the card with what the review said, or with why the pipeline failed. */
export function useAskAgentAboutMergeRequest(projectId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ number, request }: Ask) => mergeRequest.askAgent(projectId, number, request),
    onSuccess: async (_, { cardId }) => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId],
      });
    },
  });
}
