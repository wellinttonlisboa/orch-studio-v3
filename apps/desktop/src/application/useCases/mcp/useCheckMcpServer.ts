import { useGateways } from "@/application/gateways";
import { useMcpMutation } from "@/application/useCases/mcp/useMcpMutation";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

export function useCheckMcpServer() {
  const { mcp } = useGateways();
  return useMcpMutation((ref: McpServerRef) => mcp.checkMcpServer(ref));
}
