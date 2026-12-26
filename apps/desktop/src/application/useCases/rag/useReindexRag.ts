import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useReindexRag(projectId: string | null) {
  const { rag } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => {
      if (!projectId) {
        return Promise.reject(new Error("project required"));
      }
      return rag.reindexProjectRag(projectId);
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["ragStatus", projectId] });
    },
  });
}
