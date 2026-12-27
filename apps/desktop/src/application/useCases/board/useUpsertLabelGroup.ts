import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UpsertLabelGroupInput } from "@/application/ports/labelGroupsGateway";

export function useUpsertLabelGroup(projectId: string | null) {
  const { labelGroups } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: UpsertLabelGroupInput) => labelGroups.upsertLabelGroup(input),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: ["labelGroups", projectId, labelGroups.kind],
        }),
        queryClient.invalidateQueries({ queryKey: ["boardProjection"] }),
      ]);
    },
  });
}
