import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardGit } from "@/application/useCases/cardGit/invalidateCardGit";

/** Pulls the card branch with rebase. */
export function usePullCardGit(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => cardGit.pull(projectId as string, cardId as string),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardGit(client, projectId, cardId);
      }
    },
  });
}
