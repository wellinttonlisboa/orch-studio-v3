import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  McpCatalogEntry,
  McpCheck,
  McpKnowledgeExposure,
  McpSecretInput,
  McpServer,
  McpServerInput,
  McpServerOverview,
  McpSignIn,
  McpSignInRequest,
} from "@/domain/mcp/mcp";
import type { McpRegistryPage } from "@/domain/mcp/mcpRegistry";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";

/** Port for MCP servers: definitions, checks, sign-in and what others may ask. */
export interface McpGateway {
  readonly kind: TransportKind;
  listMcpServers(projectId: string | null): Promise<McpServerOverview[]>;
  listMcpCatalog(): Promise<McpCatalogEntry[]>;
  /** Servers that anybody published, by a part of the name. */
  searchMcpRegistry(text: string, from: string | null): Promise<McpRegistryPage>;
  addMcpServer(projectId: string | null, input: McpServerInput): Promise<McpServer>;
  addCatalogMcpServer(
    projectId: string | null,
    entryId: string,
    values: Record<string, string>,
  ): Promise<McpServer>;
  updateMcpServer(ref: McpServerRef, input: McpServerInput): Promise<McpServer>;
  deleteMcpServer(ref: McpServerRef): Promise<void>;
  checkMcpServer(ref: McpServerRef): Promise<McpCheck>;
  setMcpServerEnabled(ref: McpServerRef, enabled: boolean): Promise<void>;
  setMcpToolAllowed(ref: McpServerRef, tool: string, allowed: boolean): Promise<void>;
  keepMcpServerSecret(ref: McpServerRef, secret: McpSecretInput): Promise<void>;
  beginMcpSignIn(ref: McpServerRef, request: McpSignInRequest): Promise<McpSignIn>;
  getMcpSignIn(ref: McpServerRef): Promise<McpSignIn>;
  finishMcpSignIn(ref: McpServerRef, address: string): Promise<void>;
  cancelMcpSignIn(ref: McpServerRef): Promise<void>;
  signOutMcpServer(ref: McpServerRef): Promise<void>;
  getMcpKnowledgeExposure(projectId: string): Promise<McpKnowledgeExposure>;
  setMcpKnowledgeExposure(
    projectId: string,
    exposure: McpKnowledgeExposure,
  ): Promise<McpKnowledgeExposure>;
}
