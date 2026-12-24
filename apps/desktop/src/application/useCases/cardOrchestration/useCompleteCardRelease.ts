import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";

export function useCompleteCardRelease(projectId: string, cardId: string) {
  const { board, cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (postmortemSummary?: string) =>
      cardOrchestration.completeRelease(projectId, cardId, postmortemSummary),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
        }),
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({
          queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
        }),
        queryClient.invalidateQueries({
          queryKey: cardArtifactQueryKey(projectId, cardId, "release.md"),
        }),
        queryClient.invalidateQueries({
          queryKey: cardArtifactQueryKey(projectId, cardId, "postmortem.md"),
        }),
      ]);
    },
  });
}
