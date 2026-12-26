import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";
import type { UpdateRolloutValidationInput } from "@/domain/board/cardRollout";

export function useUpdateCardRolloutValidation(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateRolloutValidationInput) =>
      cardOrchestration.updateRolloutValidation(projectId, cardId, input),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
        }),
      ]);
    },
  });
}
