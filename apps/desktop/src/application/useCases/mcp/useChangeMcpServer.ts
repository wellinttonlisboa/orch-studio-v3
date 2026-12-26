import { useGateways } from "@/application/gateways";
import { useMcpMutation } from "@/application/useCases/mcp/useMcpMutation";
import type { McpSecretInput } from "@/domain/mcp/mcp";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

/** Small changes to one server. */
export function useChangeMcpServer(ref: McpServerRef) {
  const { mcp } = useGateways();
  return {
    remove: useMcpMutation(() => mcp.deleteMcpServer(ref)),
    setEnabled: useMcpMutation((enabled: boolean) => mcp.setMcpServerEnabled(ref, enabled)),
    setTool: useMcpMutation((change: { tool: string; allowed: boolean }) =>
      mcp.setMcpToolAllowed(ref, change.tool, change.allowed),
    ),
    keepSecret: useMcpMutation((secret: McpSecretInput) => mcp.keepMcpServerSecret(ref, secret)),
    signOut: useMcpMutation(() => mcp.signOutMcpServer(ref)),
  };
}
