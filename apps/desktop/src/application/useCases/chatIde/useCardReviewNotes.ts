import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Inline review notes of a card. */
export function useCardReviewNotes(projectId: string | null, cardId: string | null) {
  const { cardReviewNote } = useGateways();
  return useQuery({
    queryKey: ["cardReviewNotes", projectId, cardId, cardReviewNote.kind],
    enabled: Boolean(projectId && cardId),
    queryFn: () => cardReviewNote.list(projectId as string, cardId as string),
  });
}
