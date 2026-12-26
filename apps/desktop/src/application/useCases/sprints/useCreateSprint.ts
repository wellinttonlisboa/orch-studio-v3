import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CreateSprintInput } from "@/application/ports/sprintGateway";
import type { SprintScope } from "@/domain/sprints/sprintScope";

export function useCreateSprint(scope: SprintScope, projectId: string | null) {
  const { sprint } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: CreateSprintInput) => sprint.createSprint(scope, projectId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["sprints", scope, projectId, sprint.kind] });
    },
  });
}
