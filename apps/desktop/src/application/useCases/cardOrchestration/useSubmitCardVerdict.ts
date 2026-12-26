import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";
import type { ReviewVerdict } from "@/domain/board/cardReview";

export function useSubmitCardVerdict(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: { verdict: ReviewVerdict; notes?: string }) =>
      cardOrchestration.submitVerdict(projectId, cardId, input.verdict, input.notes),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await queryClient.invalidateQueries({ queryKey: cardReviewQueryKey(projectId, cardId) });
    },
  });
}
