import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useDeleteMemory(projectId: string | null) {
  const { knowledge } = useGateways();
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (memoryId: string) => knowledge.deleteMemory(projectId as string, memoryId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["memories", projectId] });
    },
  });
}
