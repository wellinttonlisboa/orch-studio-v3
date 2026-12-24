import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useStopCardRun(projectId: string | null, cardId: string) {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () => cardOrchestration.stopRun(projectId as string, cardId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ["cardOrchestration", "liveRun", projectId, cardId, cardOrchestration.kind],
      });
    },
  });
}
