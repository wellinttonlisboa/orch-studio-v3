import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useRunCardReviewChecks(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => cardOrchestration.runReviewChecks(projectId, cardId),
    onSuccess: async (report) => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      queryClient.setQueryData(cardReviewQueryKey(projectId, cardId), report);
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardArtifactQueryKey(projectId, cardId, "review.md"),
        }),
      ]);
    },
  });
}
