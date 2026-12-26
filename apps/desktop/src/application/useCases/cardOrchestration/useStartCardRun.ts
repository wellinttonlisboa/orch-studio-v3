import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { StartCardRunInput } from "@/application/ports/cardOrchestrationGateway";

export function useStartCardRun(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: StartCardRunInput) =>
      cardOrchestration.startRun(projectId as string, cardId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind],
      });
      await queryClient.invalidateQueries({ queryKey: ["board", projectId] });
      await queryClient.invalidateQueries({
        queryKey: ["cardJourney", projectId, cardId],
      });
      await queryClient.invalidateQueries({
        queryKey: ["flow", "questions", projectId, cardId],
      });
    },
  });
}
