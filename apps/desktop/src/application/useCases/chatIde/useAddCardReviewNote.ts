import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AddCardReviewNoteInput } from "@/domain/chatIde/cardReviewNote";

/** Keeps an inline review note and queues it for the agent. */
export function useAddCardReviewNote(projectId: string, cardId: string) {
  const { cardReviewNote } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: AddCardReviewNoteInput) => cardReviewNote.add(projectId, cardId, input),
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["cardReviewNotes", projectId, cardId] });
      void client.invalidateQueries({ queryKey: ["cardFollowUps", projectId, cardId] });
    },
  });
}
