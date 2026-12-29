import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Tells where the folder of a project is now. */
export function useMoveProject() {
  const { project } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ projectId, path }: { projectId: string; path: string }) =>
      project.moveProject(projectId, path),
    // Everything that was read came from the other folder.
    onSuccess: () => client.invalidateQueries(),
  });
}
