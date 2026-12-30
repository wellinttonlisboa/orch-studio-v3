import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Creates a workspace. */
export function useCreateProjectWorkspace() {
  const { projectWorkspace } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { name: string; id?: string; projectIds: string[] }) =>
      projectWorkspace.createWorkspace(input),
    meta: { announceFailure: true },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["project-workspaces"] });
    },
  });
}
