import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useUnstickCardRun(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => cardOrchestration.unstickRun(projectId as string, cardId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["board", projectId] });
      await queryClient.invalidateQueries({
        queryKey: ["cardJourney", projectId, cardId],
      });
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind],
      });
    },
  });
}
