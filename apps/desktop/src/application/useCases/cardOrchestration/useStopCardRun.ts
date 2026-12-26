import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

export function useStopCardRun(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: () => cardOrchestration.stopRun(projectId as string, cardId),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId as string, cardId);
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind],
      });
    },
  });
}
