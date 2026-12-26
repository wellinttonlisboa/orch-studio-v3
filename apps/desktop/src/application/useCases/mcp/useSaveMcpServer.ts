import { useGateways } from "@/application/gateways";
import { useMcpMutation } from "@/application/useCases/mcp/useMcpMutation";
import type { McpServerInput } from "@/domain/mcp/mcp";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

export type SaveMcpServerInput =
  | { mode: "add"; projectId: string | null; input: McpServerInput }
  | { mode: "catalog"; projectId: string | null; entryId: string; values: Record<string, string> }
  | { mode: "update"; ref: McpServerRef; input: McpServerInput };

export function useSaveMcpServer() {
  const { mcp } = useGateways();
  return useMcpMutation((save: SaveMcpServerInput) => {
    switch (save.mode) {
      case "add":
        return mcp.addMcpServer(save.projectId, save.input);
      case "catalog":
        return mcp.addCatalogMcpServer(save.projectId, save.entryId, save.values);
      case "update":
        return mcp.updateMcpServer(save.ref, save.input);
    }
  });
}
