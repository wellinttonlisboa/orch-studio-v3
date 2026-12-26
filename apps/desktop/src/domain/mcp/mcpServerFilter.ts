import type { McpServerOverview, McpServerStatus } from "@/domain/mcp/mcp";

export type McpServerFilter = "all" | "attention" | "ready" | "off";

export const mcpServerFilters: McpServerFilter[] = ["all", "attention", "ready", "off"];

const QUIET: McpServerStatus[] = ["ready", "off"];

/** Agents run without this server until a person does something. */
export function needsAttention(server: McpServerOverview): boolean {
  return !QUIET.includes(server.status);
}

export function mcpAddress(server: Pick<McpServerOverview, "transport">): string {
  const { kind, url, command, args } = server.transport;
  return kind === "http" ? (url ?? "") : [command, ...args].join(" ");
}

export function matchesMcpServer(
  server: McpServerOverview,
  filter: McpServerFilter,
  query: string,
): boolean {
  if (
    filter === "attention" ? !needsAttention(server) : filter !== "all" && server.status !== filter
  ) {
    return false;
  }
  const text = query.trim().toLowerCase();
  const tools = server.check?.tools.map((tool) => tool.name) ?? [];
  return [server.id, server.displayName, mcpAddress(server), ...tools].some((value) =>
    value.toLowerCase().includes(text),
  );
}
