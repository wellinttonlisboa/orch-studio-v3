import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import type { MemoryDraft } from "@/domain/knowledge/memory";

/** Writes a memory or, with an id, corrects it. Gives its id. */
export function useSaveMemory(projectId: string) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async ({ id, memory }: { id: string | null; memory: MemoryDraft }) => {
      if (id === null) {
        return (await knowledge.createMemory(projectId, memory)).id;
      }
      await knowledge.updateMemory(projectId, id, memory);
      return id;
    },
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.memories(projectId) }),
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.searches(projectId) }),
      ]),
  });
}
