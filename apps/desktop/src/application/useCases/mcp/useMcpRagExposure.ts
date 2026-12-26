import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { McpRagExposure } from "@/domain/mcp/mcp";

export function useMcpRagExposure(projectId: string | null) {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: ["mcpRagExposure", projectId, mcp.kind],
    enabled: Boolean(projectId),
    queryFn: () => mcp.getMcpRagExposure(projectId as string),
  });
}

export function useSetMcpRagExposure(projectId: string) {
  const { mcp } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (exposure: McpRagExposure) => mcp.setMcpRagExposure(projectId, exposure),
    meta: { announceFailure: true },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["mcpRagExposure", projectId] }),
  });
}
