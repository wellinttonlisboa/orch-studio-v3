import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardGit } from "@/application/useCases/cardGit/invalidateCardGit";

/** Commits staged files of a card worktree. */
export function useCommitCardGit(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: (message: string) => cardGit.commit(projectId as string, cardId as string, message),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardGit(client, projectId, cardId);
      }
    },
  });
}
