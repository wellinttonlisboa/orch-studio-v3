import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { taskPromptsQueryKey } from "@/application/useCases/cardOrchestration/taskPromptsQueryKey";
import { specKitQueryKeys } from "@/application/useCases/specKit/specKitQueryKeys";

export function useSaveSpecKitArtifact(projectId: string, cardId: string, relativePath: string) {
  const { specKit } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (content: string) =>
      specKit.writeArtifact(projectId, cardId, { relativePath, content }),
    onSuccess: () => {
      void queryClient.invalidateQueries({
        queryKey: specKitQueryKeys.artifact(projectId, cardId, relativePath, specKit.kind),
      });
      void queryClient.invalidateQueries({
        queryKey: specKitQueryKeys.artifacts(projectId, cardId, specKit.kind),
      });
      void queryClient.invalidateQueries({ queryKey: taskPromptsQueryKey(projectId, cardId) });
      void invalidateCardSituation(queryClient, projectId, cardId);
    },
  });
}
