import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

/** Starts the agent of the card with why a commit was refused. */
export function useAskAgentAboutCommit(projectId: string, cardId: string) {
  const { mergeRequest } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (output: string) => mergeRequest.askAgentAboutCommit(projectId, cardId, output),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId],
      });
    },
  });
}
