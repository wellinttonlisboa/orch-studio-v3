import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

export function useApproveCardGate(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (gate: string) => cardOrchestration.approveGate(projectId as string, cardId, gate),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId as string, cardId);
    },
  });
}
