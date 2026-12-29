import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UpdateBoardCardInput } from "@/application/ports/boardGateway";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";

/** Changes what a person says about a card: its title, description, size, and labels. */
export function useUpdateCard(projectId: string, cardId: string) {
  const { board } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: UpdateBoardCardInput) => board.updateCard(projectId, cardId, input),
    onSuccess: () => invalidateCardSituation(queryClient, projectId, cardId),
  });
}
