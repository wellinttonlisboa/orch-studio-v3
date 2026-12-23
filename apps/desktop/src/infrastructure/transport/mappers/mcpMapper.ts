import type {
  McpProbeResult,
  McpRagExposure,
  McpServer,
  McpServerInput,
  McpToolSummary,
  McpTransport,
} from "@/domain/mcp/mcp";
import type {
  McpProbeResultDto,
  McpRagExposureDto,
  McpServerDto,
  McpServerInputDto,
  McpToolSummaryDto,
  McpTransportDto,
} from "@/infrastructure/generated/bindings";

export function mapMcpTransport(dto: McpTransportDto): McpTransport {
  return {
    kind: dto.kind === "http" ? "http" : "stdio",
    command: dto.command ?? null,
    args: dto.args ?? [],
    env: dto.env ?? [],
    url: dto.url ?? null,
    headers: dto.headers ?? [],
  };
}

export function toMcpTransportDto(transport: McpTransport): McpTransportDto {
  return {
    kind: transport.kind,
    command: transport.command,
    args: transport.args,
    env: transport.env,
    url: transport.url,
    headers: transport.headers,
  };
}

export function mapMcpServer(dto: McpServerDto): McpServer {
  return {
    id: dto.id,
    displayName: dto.display_name,
    scopeKind: dto.scope_kind === "project" ? "project" : "global",
    projectId: dto.project_id ?? null,
    enabled: dto.enabled,
    transport: mapMcpTransport(dto.transport),
  };
}

export function toMcpServerInput(input: McpServerInput): McpServerInputDto {
  return {
    id: input.id,
    display_name: input.displayName,
    enabled: input.enabled,
    transport: toMcpTransportDto(input.transport),
  };
}

export function mapMcpToolSummary(dto: McpToolSummaryDto): McpToolSummary {
  return {
    name: dto.name,
    description: dto.description ?? "",
  };
}

export function mapMcpProbeResult(dto: McpProbeResultDto): McpProbeResult {
  return {
    ok: dto.ok,
    serverName: dto.server_name ?? null,
    serverVersion: dto.server_version ?? null,
    tools: dto.tools.map(mapMcpToolSummary),
    errorMessage: dto.error_message ?? null,
    latencyMs: null,
  };
}

export function mapMcpRagExposure(dto: McpRagExposureDto): McpRagExposure {
  return {
    exposeRagSearch: dto.expose_rag_search,
    exposeRagStatus: dto.expose_rag_status,
    exposeKnowledgeList: dto.expose_knowledge_list,
  };
}

export function toMcpRagExposureDto(exposure: McpRagExposure): McpRagExposureDto {
  return {
    expose_rag_search: exposure.exposeRagSearch,
    expose_rag_status: exposure.exposeRagStatus,
    expose_knowledge_list: exposure.exposeKnowledgeList,
  };
}
