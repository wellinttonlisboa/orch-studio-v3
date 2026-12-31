import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { CreateBoardCardInput } from "@/application/ports/boardGateway";
import { refreshQueries } from "@/application/refreshQueries";

export function useCreateCard(projectId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: CreateBoardCardInput) => board.createCard(projectId as string, input),
    onSuccess: async () => {
      await Promise.all([
        refreshQueries(queryClient, ["board", projectId, board.kind]),
        refreshQueries(queryClient, ["boardProjection", projectId, board.kind]),
        refreshQueries(queryClient, ["worktree"]),
      ]);
    },
  });
}
