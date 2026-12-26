import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UpdateSprintInput } from "@/application/ports/sprintGateway";
import type { SprintScope } from "@/domain/sprints/sprintScope";

export function useUpdateSprint(scope: SprintScope, projectId: string | null) {
  const { sprint } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ sprintId, input }: { sprintId: string; input: UpdateSprintInput }) =>
      sprint.updateSprint(scope, projectId, sprintId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["sprints", scope, projectId, sprint.kind] });
    },
  });
}
