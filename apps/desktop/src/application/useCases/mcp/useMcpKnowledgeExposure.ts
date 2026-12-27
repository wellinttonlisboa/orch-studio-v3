import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { McpKnowledgeExposure } from "@/domain/mcp/mcp";

export function useMcpKnowledgeExposure(projectId: string | null) {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: ["mcpKnowledgeExposure", projectId, mcp.kind],
    enabled: Boolean(projectId),
    queryFn: () => mcp.getMcpKnowledgeExposure(projectId as string),
  });
}

export function useSetMcpKnowledgeExposure(projectId: string) {
  const { mcp } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (exposure: McpKnowledgeExposure) =>
      mcp.setMcpKnowledgeExposure(projectId, exposure),
    meta: { announceFailure: true },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: ["mcpKnowledgeExposure", projectId] }),
  });
}
