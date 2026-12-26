import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { AdrWriteInput } from "@/application/ports/knowledgeGateway";

export function useCreateAdr(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: AdrWriteInput) => knowledge.createAdr(projectId as string, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["adrs", projectId, knowledge.kind] });
    },
  });
}
