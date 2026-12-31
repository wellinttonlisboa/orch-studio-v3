import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { QueueCardFollowUpInput } from "@/domain/chatIde/cardFollowUp";

/** Puts a follow-up on the queue of a card. */
export function useQueueCardFollowUp(projectId: string, cardId: string) {
  const { cardFollowUp } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: QueueCardFollowUpInput) => cardFollowUp.queue(projectId, cardId, input),
    onSettled: () => client.invalidateQueries({ queryKey: ["cardFollowUps", projectId, cardId] }),
  });
}
