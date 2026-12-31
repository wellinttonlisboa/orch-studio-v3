import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CreateBoardCardInput } from "@/application/ports/boardGateway";

export function useCreateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: CreateBoardCardInput) => board.createCard(projectId as string, input),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["worktree"] }),
      ]);
    },
  });
}
