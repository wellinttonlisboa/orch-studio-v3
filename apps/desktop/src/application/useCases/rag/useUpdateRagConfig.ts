import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { RagConfig } from "@/domain/rag/rag";

export function useUpdateRagConfig(projectId: string | null) {
  const { rag } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (config: RagConfig) => {
      if (!projectId) {
        return Promise.reject(new Error("project required"));
      }
      return rag.updateRagConfig(projectId, config);
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["ragStatus", projectId] });
    },
  });
}
