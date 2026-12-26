import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { MemoryWriteInput } from "@/application/ports/knowledgeGateway";

export function useCreateMemory(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: MemoryWriteInput) => knowledge.createMemory(projectId as string, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["memories", projectId] });
    },
  });
}
