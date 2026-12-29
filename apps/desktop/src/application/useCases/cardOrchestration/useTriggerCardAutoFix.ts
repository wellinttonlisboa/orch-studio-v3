import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useTriggerCardAutoFix(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    /** Without ids, everything that holds the verdict. */
    mutationFn: (findingIds: readonly string[]) =>
      cardOrchestration.triggerAutoFix(projectId, cardId, findingIds),
    onSuccess: async (run) => {
      const liveRun = ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind];
      queryClient.setQueryData(liveRun, run);
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({ queryKey: cardReviewQueryKey(projectId, cardId) });
    },
  });
}
