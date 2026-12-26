import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";

/** Persists edited content for a card artifact path. */
export function useSaveCardArtifact(projectId: string, cardId: string, relativePath: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (content: string) =>
      cardOrchestration.saveArtifact(projectId, cardId, relativePath, content),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: cardArtifactQueryKey(projectId, cardId, relativePath),
      });
      void invalidateCardSituation(queryClient, projectId, cardId);
    },
  });
}
