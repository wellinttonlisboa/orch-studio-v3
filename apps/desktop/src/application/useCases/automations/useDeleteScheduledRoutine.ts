import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteScheduledRoutine() {
  const { automations } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (routineId: string) => automations.deleteScheduledRoutine(routineId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["automations", "scheduledRoutines"] });
    },
  });
}
