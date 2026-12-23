import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  McpProbeResult,
  McpRagExposure,
  McpServer,
  McpServerInput,
  McpTransport,
} from "@/domain/mcp/mcp";

/** Port for MCP server registry, probes, and RAG exposure. */
export interface McpGateway {
  readonly kind: TransportKind;
  listMcpServers(projectId: string | null): Promise<McpServer[]>;
  addMcpServer(projectId: string | null, input: McpServerInput): Promise<McpServer>;
  updateMcpServer(
    projectId: string | null,
    serverId: string,
    input: McpServerInput,
  ): Promise<McpServer>;
  deleteMcpServer(projectId: string | null, serverId: string): Promise<void>;
  probeMcpServer(transport: McpTransport): Promise<McpProbeResult>;
  getMcpRagExposure(projectId: string): Promise<McpRagExposure>;
  setMcpRagExposure(projectId: string, exposure: McpRagExposure): Promise<McpRagExposure>;
}
