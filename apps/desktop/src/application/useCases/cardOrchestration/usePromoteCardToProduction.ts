import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";

export function usePromoteCardToProduction(projectId: string, cardId: string) {
  const { board, cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => cardOrchestration.promoteToProduction(projectId, cardId),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
        }),
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({
          queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
        }),
      ]);
    },
  });
}
