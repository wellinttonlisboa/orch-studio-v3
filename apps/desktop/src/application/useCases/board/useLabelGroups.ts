import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { UpsertLabelGroupInput } from "@/application/ports/labelGroupsGateway";

export function useLabelGroups(projectId: string | null) {
  const { labelGroups } = useGateways();
  return useQuery({
    queryKey: ["labelGroups", projectId, labelGroups.kind],
    queryFn: () => labelGroups.listLabelGroups(projectId),
  });
}

export function useUpsertLabelGroup(projectId: string | null) {
  const { labelGroups } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: UpsertLabelGroupInput) => labelGroups.upsertLabelGroup(input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ["labelGroups", projectId, labelGroups.kind],
      });
      await queryClient.invalidateQueries({ queryKey: ["boardProjection"] });
    },
  });
}

export function useDeleteLabelGroup(projectId: string | null) {
  const { labelGroups } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => labelGroups.deleteLabelGroup(id, projectId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ["labelGroups", projectId, labelGroups.kind],
      });
    },
  });
}
