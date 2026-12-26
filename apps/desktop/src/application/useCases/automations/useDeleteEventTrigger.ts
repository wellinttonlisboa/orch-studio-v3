import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useDeleteEventTrigger() {
  const { automations } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (triggerId: string) => automations.deleteEventTrigger(triggerId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["automations", "eventTriggers"] });
    },
  });
}
