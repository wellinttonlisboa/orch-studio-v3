import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";

export function usePromoteCardToProduction(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => cardOrchestration.promoteToProduction(projectId, cardId),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
        }),
      ]);
    },
  });
}
