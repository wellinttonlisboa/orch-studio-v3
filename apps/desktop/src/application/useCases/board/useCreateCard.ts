import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { CreateBoardCardInput } from "@/application/ports/boardGateway";

export function useCreateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: CreateBoardCardInput) => board.createCard(projectId as string, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] });
    },
  });
}
