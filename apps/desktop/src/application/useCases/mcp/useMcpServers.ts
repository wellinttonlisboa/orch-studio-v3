import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useMcpServers(projectId: string | null, includeGlobal: boolean) {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: ["mcpServers", projectId, includeGlobal, mcp.kind],
    queryFn: async () => {
      const global = includeGlobal ? await mcp.listMcpServers(null) : [];
      const scoped = projectId ? await mcp.listMcpServers(projectId) : [];
      return [...global, ...scoped];
    },
  });
}
