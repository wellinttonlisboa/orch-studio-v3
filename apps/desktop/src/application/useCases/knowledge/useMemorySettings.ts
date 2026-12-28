import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import type { MemoryChoices } from "@/domain/knowledge/memorySettings";

/** Whether the agents of a project are reminded or, with null, the ones of all of them. */
export function useMemorySettings(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.settings, projectId, knowledge.kind],
    queryFn: () => knowledge.memorySettings(projectId),
  });
}

/** Changes one thing of what is on file, so two changes in a row do not undo each other. */
export function useSaveMemorySettings(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    scope: { id: "memory-settings" },
    mutationFn: async (change: Partial<MemoryChoices>) => {
      const { own } = await knowledge.memorySettings(projectId);
      return knowledge.saveMemorySettings(projectId, { ...own, ...change });
    },
    // The general one also changes what comes out in each project.
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.settings }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.reading }),
      ]),
  });
}
