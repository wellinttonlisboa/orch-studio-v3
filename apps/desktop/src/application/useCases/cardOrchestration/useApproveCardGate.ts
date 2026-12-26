import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useApproveCardGate(projectId: string | null, cardId: string) {
  const { board, cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (gate: string) => cardOrchestration.approveGate(projectId as string, cardId, gate),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
        queryClient.invalidateQueries({
          queryKey: ["cardJourney", projectId, cardId, board.kind],
        }),
        queryClient.invalidateQueries({
          queryKey: ["cardOrchestration", "reconcile", projectId, cardId, cardOrchestration.kind],
        }),
      ]);
    },
  });
}
