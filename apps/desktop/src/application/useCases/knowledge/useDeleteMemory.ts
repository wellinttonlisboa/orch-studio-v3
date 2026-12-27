import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

export function useDeleteMemory(projectId: string) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (memoryId: string) => knowledge.deleteMemory(projectId, memoryId),
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.memories(projectId) }),
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.searches(projectId) }),
      ]),
  });
}
