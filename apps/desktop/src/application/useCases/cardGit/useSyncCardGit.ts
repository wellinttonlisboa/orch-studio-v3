import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardGit } from "@/application/useCases/cardGit/invalidateCardGit";

/** Fetches and rebases the card branch onto its base. */
export function useSyncCardGit(projectId: string | null, cardId: string | null) {
  const { cardGit } = useGateways();
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => cardGit.sync(projectId as string, cardId as string),
    onSuccess: async () => {
      if (projectId && cardId) {
        await invalidateCardGit(client, projectId, cardId);
      }
    },
  });
}
