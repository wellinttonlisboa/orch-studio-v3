import type { McpServer } from "@/domain/mcp/mcp";

/** Where a server lives; without a project it belongs to the person. */
export type McpServerRef = { projectId: string | null; id: string };

export function mcpServerRef(server: McpServer): McpServerRef {
  return { projectId: server.scopeKind === "project" ? server.projectId : null, id: server.id };
}

export function sameMcpServer(server: McpServer, ref: McpServerRef | null): boolean {
  const own = mcpServerRef(server);
  return ref !== null && own.id === ref.id && own.projectId === ref.projectId;
}
