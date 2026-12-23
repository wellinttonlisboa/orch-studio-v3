import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useUpdateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { cardId: string; title: string }) =>
      board.updateCard(projectId as string, input.cardId, input.title),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}
