import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardGit } from "@/application/useCases/cardGit/invalidateCardGit";

/** Unstages files of a card worktree. */
export function useUnstageCardGitFiles(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (paths: string[]) => cardGit.unstage(projectId as string, cardId as string, paths),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardGit(client, projectId, cardId);
      }
    },
  });
}
