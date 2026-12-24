import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";

/** Persists edited content for a card artifact path. */
export function useSaveCardArtifact(projectId: string, cardId: string, relativePath: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (content: string) =>
      cardOrchestration.saveArtifact(projectId, cardId, relativePath, content),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: cardArtifactQueryKey(projectId, cardId, relativePath),
      });
      void queryClient.invalidateQueries({ queryKey: ["card-reconcile", projectId, cardId] });
    },
  });
}
