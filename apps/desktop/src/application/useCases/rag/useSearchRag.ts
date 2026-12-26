import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useSearchRag(projectId: string | null) {
  const { rag } = useGateways();
  return useMutation({
    mutationFn: ({ query, limit }: { query: string; limit: number }) => {
      if (!projectId) {
        return Promise.reject(new Error("project required"));
      }
      return rag.searchProjectRag(projectId, query, limit);
    },
  });
}
