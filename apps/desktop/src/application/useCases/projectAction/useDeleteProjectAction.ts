import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectActionsKey } from "@/application/useCases/projectAction/projectActionsKey";

export function useDeleteProjectAction(projectId: string) {
  const { projectAction } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (actionId: string) => projectAction.remove(projectId, actionId),
    onSuccess: () => client.invalidateQueries({ queryKey: projectActionsKey(projectId) }),
  });
}
