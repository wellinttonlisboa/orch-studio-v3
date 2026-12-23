import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { RuleWriteInput } from "@/application/ports/knowledgeGateway";

export function useUpdateRule(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ ruleId, input }: { ruleId: string; input: RuleWriteInput }) =>
      knowledge.updateRule(projectId as string, ruleId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["rules", projectId, knowledge.kind] });
    },
  });
}
