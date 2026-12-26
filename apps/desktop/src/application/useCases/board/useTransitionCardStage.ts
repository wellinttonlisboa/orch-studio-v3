import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { invalidateCardSituation } from "@/application/useCases/board/invalidateCardSituation";
import { invalidateCardWorktreeQueries } from "@/application/useCases/worktree/invalidateCardWorktreeQueries";
import type { CardWorkStage } from "@/domain/board/cardStage";

export function useTransitionCardStage(projectId: string | null, cardId: string | null) {
  const { board, worktree } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (stage: CardWorkStage) =>
      board.transitionStage(projectId as string, cardId as string, stage),
    onSuccess: async (_data, stage) => {
      await invalidateCardSituation(queryClient, projectId as string, cardId as string);
      if (stage === "implement" && projectId && cardId) {
        await invalidateCardWorktreeQueries(
          queryClient,
          projectId,
          cardId,
          worktree.kind,
          board.kind,
        );
      }
    },
    onSettled: async () => {
      if (!projectId || !cardId) {
        return;
      }
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["stageHookExecutions", projectId, cardId] }),
        queryClient.invalidateQueries({ queryKey: ["journal-entries"] }),
      ]);
    },
  });
}
