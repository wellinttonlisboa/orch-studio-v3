import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { UpsertScheduledRoutineInput } from "@/domain/automations/scheduledRoutine";

export function useUpsertScheduledRoutine() {
  const { automations } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: UpsertScheduledRoutineInput) => automations.upsertScheduledRoutine(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["automations", "scheduledRoutines"] });
    },
  });
}
