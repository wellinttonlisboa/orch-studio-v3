import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useRunCardReviewChecks(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => cardOrchestration.runReviewChecks(projectId, cardId),
    onSuccess: (report) => {
      queryClient.setQueryData(cardReviewQueryKey(projectId, cardId), report);
    },
  });
}
