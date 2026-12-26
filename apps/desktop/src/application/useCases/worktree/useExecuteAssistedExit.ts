import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardWorktreeQueries } from "@/application/useCases/worktree/invalidateCardWorktreeQueries";

export function useExecuteAssistedExit(projectId: string | null, cardId: string | null) {
  const { worktree, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (title?: string | null) =>
      worktree.executeAssistedExit(projectId as string, cardId as string, title),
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
