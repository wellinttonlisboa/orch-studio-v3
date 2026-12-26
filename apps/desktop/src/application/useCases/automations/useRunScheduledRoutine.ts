import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useRunScheduledRoutine() {
  const { automations } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (routineId: string) => automations.runScheduledRoutine(routineId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["automations", "runs"] });
      await queryClient.invalidateQueries({ queryKey: ["automations", "scheduledRoutines"] });
    },
  });
}
