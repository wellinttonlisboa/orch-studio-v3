import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { RuleWriteInput } from "@/application/ports/knowledgeGateway";

export function useCreateRule(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: RuleWriteInput) => knowledge.createRule(projectId as string, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["rules", projectId, knowledge.kind] });
    },
  });
}
