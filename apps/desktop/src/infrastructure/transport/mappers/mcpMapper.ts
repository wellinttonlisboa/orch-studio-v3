import type {
  McpCatalogEntry,
  McpCheck,
  McpRagExposure,
  McpServer,
  McpServerInput,
  McpServerOverview,
  McpServerStatus,
  McpSignIn,
  McpSignInRequest,
  McpSignInState,
  McpTransport,
} from "@/domain/mcp/mcp";
import type { McpRegistryPage, McpRegistrySource } from "@/domain/mcp/mcpRegistry";
import type {
  McpCatalogEntryDto,
  McpProbeResultDto,
  McpRagExposureDto,
  McpRegistryPageDto,
  McpServerDto,
  McpServerInputDto,
  McpServerOverviewDto,
  McpSignInDto,
  McpSignInRequestDto,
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
    secrets: input.secrets,
  };
}

export function mapMcpCheck(dto: McpProbeResultDto): McpCheck {
  return {
    failure: dto.failure ?? null,
    detail: dto.detail ?? null,
    tools: dto.tools.map((tool) => ({
      name: tool.name,
      description: tool.description ?? "",
      access: tool.access === "read" ? "read" : "write",
      allowed: tool.allowed,
    })),
  };
}

export function mapMcpServerOverview(dto: McpServerOverviewDto): McpServerOverview {
  return {
    ...mapMcpServer(dto.server),
    status: dto.status as McpServerStatus,
    keys: dto.keys,
    check: dto.check ? mapMcpCheck(dto.check) : null,
    checkedAt: dto.checked_at_unix_ms ?? null,
    session: dto.session
      ? {
          issuer: dto.session.issuer,
          signedInAt: dto.session.signed_in_at_unix_ms,
          expiresAt: dto.session.expires_at_unix_ms ?? null,
          renews: dto.session.renews,
        }
      : null,
  };
}

export function mapMcpCatalogEntry(dto: McpCatalogEntryDto): McpCatalogEntry {
  return {
    id: dto.id,
    name: dto.name,
    publisher: dto.publisher,
    official: dto.official,
    category: dto.category,
    icon: dto.icon ?? null,
    transport: mapMcpTransport(dto.transport),
    inputs: dto.inputs,
    signIn: dto.sign_in as McpCatalogEntry["signIn"],
    setupUrl: dto.setup_url ?? null,
  };
}

export function mapMcpSignIn(dto: McpSignInDto): McpSignIn {
  return { ...dto, state: dto.state as McpSignInState, detail: dto.detail ?? null };
}

export function toMcpSignInRequestDto(request: McpSignInRequest): McpSignInRequestDto {
  return {
    client_id: request.clientId,
    client_secret: request.clientSecret,
    done_title: request.doneTitle,
    done_text: request.doneText,
    failed_title: request.failedTitle,
    failed_text: request.failedText,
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

export function mapMcpRegistryPage(dto: McpRegistryPageDto): McpRegistryPage {
  return {
    next: dto.next ?? null,
    servers: dto.servers.map((server) => ({
      name: server.name,
      title: server.title,
      description: server.description,
      version: server.version,
      publisherKind: server.publisher_kind === "github" ? "github" : "domain",
      publisher: server.publisher,
      repository: server.repository ?? null,
      publishedAt: server.published_at ?? null,
      recommended: server.recommended ?? null,
      options: server.options.map((option) => ({
        source: option.source as McpRegistrySource,
        transport: mapMcpTransport(option.transport),
        inputs: option.inputs.map((input) => ({ ...input, default: input.default ?? null })),
        programMissing: option.program_missing,
      })),
    })),
  };
}
