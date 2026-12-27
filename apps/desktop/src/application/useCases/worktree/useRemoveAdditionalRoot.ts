import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useRemoveAdditionalRoot(projectId: string | null) {
  const { worktree, project } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (rootId: string) => worktree.removeAdditionalRoot(projectId as string, rootId),
    onSuccess: async () => {
      if (projectId) {
        await Promise.all([
          queryClient.invalidateQueries({
            queryKey: ["worktree", "additionalRoots", projectId, worktree.kind],
          }),
          queryClient.invalidateQueries({ queryKey: ["projects", "hub", project.kind] }),
        ]);
      }
    },
  });
}
