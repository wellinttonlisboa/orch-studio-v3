import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardWorktreeQueries } from "@/application/useCases/worktree/invalidateCardWorktreeQueries";

export function useSyncWorktreeWithBase(projectId: string | null, cardId: string | null) {
  const { worktree, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (mode: "rebase" | "merge") =>
      worktree.syncWorktreeWithBase(projectId as string, cardId as string, mode),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardWorktreeQueries(
          queryClient,
          projectId,
          cardId,
          worktree.kind,
          board.kind,
        );
      }
    },
  });
}
