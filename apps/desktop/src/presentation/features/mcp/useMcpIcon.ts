import { useMcpCatalog } from "@/application/useCases/mcp/useMcpCatalog";
import type { McpServer } from "@/domain/mcp/mcp";
import { mcpAddress } from "@/domain/mcp/mcpServerFilter";

/** Logo of a server: by its address, or by the name it was given. */
export function useMcpIcon(): (server: McpServer) => string | null {
  const { data = [] } = useMcpCatalog();
  return (server) => {
    const address = mcpAddress(server);
    const entry =
      data.find((candidate) => mcpAddress(candidate) === address) ??
      data.find((candidate) => candidate.id === server.id);
    return entry?.icon ?? null;
  };
}
