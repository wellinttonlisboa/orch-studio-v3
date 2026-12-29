import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

/** Leaves a finding out of the verdict for a reason, or brings it back without one. */
export function useDismissReviewFinding(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ findingId, reason }: { findingId: string; reason: string | null }) =>
      cardOrchestration.dismissFinding(projectId, cardId, findingId, reason),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({ queryKey: cardReviewQueryKey(projectId, cardId) });
    },
  });
}
