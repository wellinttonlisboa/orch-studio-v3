import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { TransitionCardJourneyStepInput } from "@/application/ports/boardGateway";

export function useTransitionCardJourneyStep(projectId: string | null, cardId: string | null) {
  const { board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: TransitionCardJourneyStepInput) =>
      board.transitionJourneyStep(projectId as string, cardId as string, input),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["board", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection", projectId, board.kind] }),
        queryClient.invalidateQueries({ queryKey: ["cardJourney", projectId, cardId, board.kind] }),
      ]);
    },
  });
}
