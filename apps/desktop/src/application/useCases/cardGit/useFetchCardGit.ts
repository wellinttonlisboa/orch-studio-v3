import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardGit } from "@/application/useCases/cardGit/invalidateCardGit";

/** Fetches remotes of a card worktree. */
export function useFetchCardGit(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => cardGit.fetch(projectId as string, cardId as string),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardGit(client, projectId, cardId);
      }
    },
  });
}
