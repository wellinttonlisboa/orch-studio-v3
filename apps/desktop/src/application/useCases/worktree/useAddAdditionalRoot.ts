import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AdditionalRoot } from "@/domain/worktree/additionalRoot";

export function useAddAdditionalRoot(projectId: string | null) {
  const { worktree, project } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: Omit<AdditionalRoot, "id"> & { id: string }) =>
      worktree.addAdditionalRoot(projectId as string, input),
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
