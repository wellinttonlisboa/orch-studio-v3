import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { cardArtifactQueryKey } from "@/application/useCases/cardOrchestration/cardArtifactQueryKey";
import { cardRolloutQueryKey } from "@/application/useCases/cardOrchestration/cardRolloutQueryKey";
import type { RecordCardDeploymentInput } from "@/domain/board/cardRollout";

export function useRecordCardDeployment(projectId: string, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: RecordCardDeploymentInput) =>
      cardOrchestration.recordDeployment(projectId, cardId, input),
    onSuccess: async () => {
      await invalidateCardSituation(queryClient, projectId, cardId);
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: cardRolloutQueryKey(projectId, cardId, cardOrchestration.kind),
        }),
        queryClient.invalidateQueries({
          queryKey: cardArtifactQueryKey(projectId, cardId, "release.md"),
        }),
      ]);
    },
  });
}
