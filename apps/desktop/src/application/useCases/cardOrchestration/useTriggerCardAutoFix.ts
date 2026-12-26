import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useTriggerCardAutoFix(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (providerSlug: string) =>
      cardOrchestration.triggerAutoFix(projectId, cardId, providerSlug),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({ queryKey: cardReviewQueryKey(projectId, cardId) });
    },
  });
}
