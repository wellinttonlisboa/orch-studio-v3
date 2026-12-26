import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { MemoryWriteInput } from "@/application/ports/knowledgeGateway";

export function useUpdateMemory(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ memoryId, input }: { memoryId: string; input: MemoryWriteInput }) =>
      knowledge.updateMemory(projectId as string, memoryId, input),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["memories", projectId] });
    },
  });
}
