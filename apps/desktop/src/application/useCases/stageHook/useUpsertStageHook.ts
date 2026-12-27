import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UpsertStageHookInput } from "@/domain/stageHook/stageHook";

export function useUpsertStageHook() {
  const { stageHooks, board } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    meta: { announceFailure: true },
    mutationFn: (input: UpsertStageHookInput) => stageHooks.upsertStageHook(input),
    onSuccess: async (hook) => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["stageHooks"] }),
        hook.projectId
          ? queryClient.invalidateQueries({
              queryKey: ["boardProjection", hook.projectId, board.kind],
            })
          : Promise.resolve(),
      ]);
    },
  });
}
