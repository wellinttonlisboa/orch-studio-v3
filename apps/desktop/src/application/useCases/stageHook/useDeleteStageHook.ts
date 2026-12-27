import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { StageHook } from "@/domain/stageHook/stageHook";

export function useDeleteStageHook() {
  const { stageHooks } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ id, projectId }: Pick<StageHook, "id" | "projectId">) =>
      stageHooks.deleteStageHook(id, projectId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["stageHooks"] });
    },
  });
}
