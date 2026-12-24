import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";
import { cardReviewQueryKey } from "@/application/useCases/cardOrchestration/cardReviewQueryKey";

export function useRunCardReviewChecks(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => cardOrchestration.runReviewChecks(projectId, cardId),
    onSuccess: async (report) => {
      queryClient.setQueryData(cardReviewQueryKey(projectId, cardId), report);
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardArtifactQueryKey(projectId, cardId, "review.md"),
        }),
        queryClient.invalidateQueries({
          queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
        }),
      ]);
    },
  });
}
