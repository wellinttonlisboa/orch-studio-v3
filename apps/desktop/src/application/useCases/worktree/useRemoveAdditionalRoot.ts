import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useRemoveAdditionalRoot(projectId: string | null) {
  const { worktree } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (rootId: string) => worktree.removeAdditionalRoot(projectId as string, rootId),
    onSuccess: async () => {
      if (projectId) {
        await queryClient.invalidateQueries({
          queryKey: ["worktree", "additionalRoots", projectId, worktree.kind],
        });
      }
    },
  });
}
