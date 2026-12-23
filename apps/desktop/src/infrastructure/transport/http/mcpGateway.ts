import type { McpGateway } from "@/application/ports/mcpGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  McpProbeResultDto,
  McpRagExposureDto,
  McpServerDto,
  McpServerInputDto,
  McpTransportDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapMcpProbeResult,
  mapMcpRagExposure,
  mapMcpServer,
  toMcpRagExposureDto,
  toMcpServerInput,
  toMcpTransportDto,
} from "@/infrastructure/transport/mappers/mcpMapper";

export function createHttpMcpGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): McpGateway {
  return {
    kind,
    async listMcpServers(projectId) {
      const path = projectId
        ? `/api/projects/${encodeURIComponent(projectId)}/mcp/servers`
        : "/api/mcp/servers";
      const dtos = await getJson<McpServerDto[]>(apiUrl(path, baseUrl));
      return dtos.map(mapMcpServer);
    },
    async addMcpServer(projectId, input) {
      const path = projectId
        ? `/api/projects/${encodeURIComponent(projectId)}/mcp/servers`
        : "/api/mcp/servers";
      const body: McpServerInputDto = toMcpServerInput(input);
      const dto = await postJson<McpServerDto>(apiUrl(path, baseUrl), body);
      return mapMcpServer(dto);
    },
    async updateMcpServer(projectId, serverId, input) {
      const path = projectId
        ? `/api/projects/${encodeURIComponent(projectId)}/mcp/servers/${encodeURIComponent(serverId)}`
        : `/api/mcp/servers/${encodeURIComponent(serverId)}`;
      const dto = await postJson<McpServerDto>(apiUrl(path, baseUrl), toMcpServerInput(input));
      return mapMcpServer(dto);
    },
    async deleteMcpServer(projectId, serverId) {
      const path = projectId
        ? `/api/projects/${encodeURIComponent(projectId)}/mcp/servers/${encodeURIComponent(serverId)}`
        : `/api/mcp/servers/${encodeURIComponent(serverId)}`;
      await deleteJson(apiUrl(path, baseUrl));
    },
    async probeMcpServer(transport) {
      const body: McpTransportDto = toMcpTransportDto(transport);
      const dto = await postJson<McpProbeResultDto>(apiUrl("/api/mcp/probe", baseUrl), body);
      return mapMcpProbeResult(dto);
    },
    async getMcpRagExposure(projectId) {
      const dto = await getJson<McpRagExposureDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/mcp/rag-exposure`, baseUrl),
      );
      return mapMcpRagExposure(dto);
    },
    async setMcpRagExposure(projectId, exposure) {
      const dto = await postJson<McpRagExposureDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/mcp/rag-exposure`, baseUrl),
        toMcpRagExposureDto(exposure),
      );
      return mapMcpRagExposure(dto);
    },
  };
}
