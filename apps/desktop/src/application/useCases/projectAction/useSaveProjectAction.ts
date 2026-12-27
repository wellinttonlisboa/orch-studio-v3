import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectActionsKey } from "@/application/useCases/projectAction/projectActionsKey";
import type { ProjectActionDraft } from "@/domain/projectAction/projectAction";

/** Creates or changes an action. Who writes a command here lets it run here. */
export function useSaveProjectAction(projectId: string) {
  const { projectAction } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (action: ProjectActionDraft) => projectAction.save(projectId, action),
    onSuccess: () => client.invalidateQueries({ queryKey: projectActionsKey(projectId) }),
  });
}
