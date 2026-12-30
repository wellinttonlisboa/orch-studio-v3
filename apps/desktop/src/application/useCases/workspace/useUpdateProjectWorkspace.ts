import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Changes the members of a workspace. */
export function useUpdateProjectWorkspace() {
  const { projectWorkspace } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { id: string; name?: string; projectIds: string[] }) =>
      projectWorkspace.updateWorkspace(input.id, {
        name: input.name,
        projectIds: input.projectIds,
      }),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["project-workspaces"] });
    },
  });
}
