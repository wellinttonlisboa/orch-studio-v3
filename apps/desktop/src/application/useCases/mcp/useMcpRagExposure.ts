import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";
import type { McpRagExposure } from "@/domain/mcp/mcp";

export function useMcpRagExposure(projectId: string | null) {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: ["mcpRagExposure", projectId, mcp.kind],
    enabled: Boolean(projectId),
    queryFn: () => mcp.getMcpRagExposure(projectId as string),
  });
}

export function useSetMcpRagExposure(projectId: string | null) {
  const { mcp } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (exposure: McpRagExposure) => {
      if (!projectId) {
        return Promise.reject(new Error("project required"));
      }
      return mcp.setMcpRagExposure(projectId, exposure);
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["mcpRagExposure", projectId] });
    },
  });
}
