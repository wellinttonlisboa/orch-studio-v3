import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteStageHook() {
  const { stageHooks } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (hookId: string) => stageHooks.deleteStageHook(hookId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["stageHooks"] });
    },
  });
}
