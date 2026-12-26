import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UpsertEventTriggerInput } from "@/domain/automations/eventTrigger";

export function useUpsertEventTrigger() {
  const { automations } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: UpsertEventTriggerInput) => automations.upsertEventTrigger(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["automations", "eventTriggers"] });
    },
  });
}
