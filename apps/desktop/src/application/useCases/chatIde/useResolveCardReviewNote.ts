import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Marks an inline review note resolved. */
export function useResolveCardReviewNote(projectId: string, cardId: string) {
  const { cardReviewNote } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (noteId: string) => cardReviewNote.resolve(projectId, cardId, noteId),
    onSettled: () => client.invalidateQueries({ queryKey: ["cardReviewNotes", projectId, cardId] }),
  });
}
