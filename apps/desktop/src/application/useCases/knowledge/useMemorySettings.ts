import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";

/** Whether the agents of a project are reminded or, with null, the ones of all of them. */
export function useMemorySettings(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.settings, projectId, knowledge.kind],
    queryFn: () => knowledge.memorySettings(projectId),
  });
}

export function useSaveMemorySettings(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (remember: boolean | null) => knowledge.saveMemorySettings(projectId, remember),
    // The general one also changes what comes out in each project.
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: knowledgeQueryKeys.settings }),
        queryClient.invalidateQueries({ queryKey: settingsQueryKeys.projectOverrides }),
      ]),
  });
}
