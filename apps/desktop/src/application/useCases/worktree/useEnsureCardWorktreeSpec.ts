import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import { invalidateCardWorktreeQueries } from "@/application/useCases/worktree/invalidateCardWorktreeQueries";

export function useEnsureCardWorktreeSpec(projectId: string | null, cardId: string | null) {
  const { worktree, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { baseBranchOverride?: string | null; overrideReason?: string | null }) =>
      worktree.ensureCardWorktreeSpec(projectId as string, cardId as string, input),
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
