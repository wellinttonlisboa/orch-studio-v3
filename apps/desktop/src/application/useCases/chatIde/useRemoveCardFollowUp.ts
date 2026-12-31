import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Takes a follow-up out of the queue of a card. */
export function useRemoveCardFollowUp(projectId: string, cardId: string) {
  const { cardFollowUp } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (id: string) => cardFollowUp.remove(projectId, cardId, id),
    onSettled: () => client.invalidateQueries({ queryKey: ["cardFollowUps", projectId, cardId] }),
  });
}
