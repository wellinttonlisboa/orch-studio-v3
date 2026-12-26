import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { AdditionalRoot } from "@/domain/worktree/additionalRoot";

export function useAddAdditionalRoot(projectId: string | null) {
  const { worktree } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: Omit<AdditionalRoot, "id"> & { id: string }) =>
      worktree.addAdditionalRoot(projectId as string, input),
    onSuccess: async () => {
      if (projectId) {
        await queryClient.invalidateQueries({
          queryKey: ["worktree", "additionalRoots", projectId, worktree.kind],
        });
      }
    },
  });
}
