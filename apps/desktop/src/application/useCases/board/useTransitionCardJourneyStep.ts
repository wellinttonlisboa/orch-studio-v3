import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { TransitionCardJourneyStepInput } from "@/application/ports/boardGateway";
import { invalidateCardWorktreeQueries } from "@/application/useCases/worktree/invalidateCardWorktreeQueries";

export function useTransitionCardJourneyStep(projectId: string | null, cardId: string | null) {
  const { board, worktree } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: TransitionCardJourneyStepInput) =>
      board.transitionJourneyStep(projectId as string, cardId as string, input),
    onSuccess: async (_data, input) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["cardJourney", projectId, cardId, board.kind] }),
      ]);
      if (input.step === "implement" && projectId && cardId) {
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
