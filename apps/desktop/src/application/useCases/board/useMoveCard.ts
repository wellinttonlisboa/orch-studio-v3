import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { CardStatus } from "@/domain/board/cardStatus";

export function useMoveCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: { cardId: string; status: CardStatus }) =>
      board.moveCard(projectId as string, input.cardId, input.status),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
      ]);
    },
  });
}
