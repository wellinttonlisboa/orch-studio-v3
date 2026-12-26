import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AdrWriteInput } from "@/application/ports/knowledgeGateway";

export function useUpdateAdr(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ adrId, input }: { adrId: string; input: AdrWriteInput }) =>
      knowledge.updateAdr(projectId as string, adrId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["adrs", projectId, knowledge.kind] });
    },
  });
}
