import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteRule(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (ruleId: string) => knowledge.deleteRule(projectId as string, ruleId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["rules", projectId, knowledge.kind] });
    },
  });
}
