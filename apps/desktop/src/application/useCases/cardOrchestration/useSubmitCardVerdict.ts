import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";
import type { ReviewVerdict } from "@/domain/board/cardReview";

export function useSubmitCardVerdict(projectId: string, cardId: string) {
  const { board, cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { verdict: ReviewVerdict; notes?: string }) =>
      cardOrchestration.submitVerdict(projectId, cardId, input.verdict, input.notes),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
      await queryClient.invalidateQueries({ queryKey: cardReviewQueryKey(projectId, cardId) });
    },
  });
}
