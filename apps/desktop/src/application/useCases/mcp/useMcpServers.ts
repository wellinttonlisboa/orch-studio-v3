import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { mcpQueryKeys } from "@/application/useCases/mcp/mcpQueryKeys";

/** The person's own servers, followed by those of the project when there is one. */
export function useMcpServers(projectId: string | null) {
  const { mcp } = useGateways();
  return useQuery({
    queryKey: mcpQueryKeys.serversOf(projectId),
    queryFn: async () => {
      const [own, project] = await Promise.all([
        mcp.listMcpServers(null),
        projectId ? mcp.listMcpServers(projectId) : [],
      ]);
      return [...own, ...project];
    },
  });
}
