import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteLabelGroup(projectId: string | null) {
  const { labelGroups } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (id: string) => labelGroups.deleteLabelGroup(id, projectId),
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
