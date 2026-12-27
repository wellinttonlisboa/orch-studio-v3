import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

export const mcpQueryKeys = {
  servers: ["mcp", "servers"] as const,
  serversOf: (projectId: string | null) => [...mcpQueryKeys.servers, projectId] as const,
  catalog: ["mcp", "catalog"] as const,
  registry: (text: string) => ["mcp", "registry", text] as const,
  signIn: (ref: McpServerRef) => ["mcp", "signIn", ref.projectId, ref.id] as const,
};
