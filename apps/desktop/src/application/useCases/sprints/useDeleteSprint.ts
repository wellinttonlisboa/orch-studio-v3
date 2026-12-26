import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SprintScope } from "@/domain/sprints/sprintScope";

export function useDeleteSprint(scope: SprintScope, projectId: string | null) {
  const { sprint } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (sprintId: string) => sprint.deleteSprint(scope, projectId, sprintId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["sprints", scope, projectId, sprint.kind] });
    },
  });
}
