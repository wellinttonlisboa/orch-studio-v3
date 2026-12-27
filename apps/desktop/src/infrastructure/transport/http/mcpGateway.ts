import type { McpGateway } from "@/application/ports/mcpGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { McpServerRef } from "@/domain/mcp/mcpServerRef";
import type {
  McpCatalogAddDto,
  McpCatalogEntryDto,
  McpKnowledgeExposureDto,
  McpProbeResultDto,
  McpRegistryPageDto,
  McpSecretInputDto,
  McpServerDto,
  McpServerOverviewDto,
  McpServerSwitchDto,
  McpSignInDto,
  McpSignInLandingDto,
  McpToolSwitchDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapMcpCatalogEntry,
  mapMcpCheck,
  mapMcpKnowledgeExposure,
  mapMcpRegistryPage,
  mapMcpServer,
  mapMcpServerOverview,
  mapMcpSignIn,
  toMcpKnowledgeExposureDto,
  toMcpServerInput,
  toMcpSignInRequestDto,
} from "@/infrastructure/transport/mappers/mcpMapper";

export function createHttpMcpGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): McpGateway {
  const servers = (projectId: string | null, path = "") => {
    const scope = projectId ? `/api/projects/${encodeURIComponent(projectId)}` : "/api";
    return apiUrl(`${scope}/mcp/servers${path}`, baseUrl);
  };
  const server = (ref: McpServerRef, path = "") =>
    servers(ref.projectId, `/${encodeURIComponent(ref.id)}${path}`);
  const exposure = (projectId: string) =>
    apiUrl(`/api/projects/${encodeURIComponent(projectId)}/mcp/knowledge-exposure`, baseUrl);

  return {
    kind,
    async listMcpServers(projectId) {
      const dtos = await getJson<McpServerOverviewDto[]>(servers(projectId));
      return dtos.map(mapMcpServerOverview);
    },
    async listMcpCatalog() {
      const dtos = await getJson<McpCatalogEntryDto[]>(apiUrl("/api/mcp/catalog", baseUrl));
      return dtos.map(mapMcpCatalogEntry);
    },
    async searchMcpRegistry(text, from) {
      const query = new URLSearchParams({ text, ...(from ? { from } : {}) });
      const url = apiUrl(`/api/mcp/registry?${query}`, baseUrl);
      return mapMcpRegistryPage(await getJson<McpRegistryPageDto>(url));
    },
    async addMcpServer(projectId, input) {
      return mapMcpServer(
        await postJson<McpServerDto>(servers(projectId), toMcpServerInput(input)),
      );
    },
    async addCatalogMcpServer(projectId, entryId, values) {
      const body: McpCatalogAddDto = { entry_id: entryId, values };
      return mapMcpServer(await postJson<McpServerDto>(servers(projectId, "/from-catalog"), body));
    },
    async updateMcpServer(ref, input) {
      return mapMcpServer(await postJson<McpServerDto>(server(ref), toMcpServerInput(input)));
    },
    deleteMcpServer: (ref) => deleteJson(server(ref)),
    async checkMcpServer(ref) {
      return mapMcpCheck(await postJson<McpProbeResultDto>(server(ref, "/check"), null));
    },
    setMcpServerEnabled(ref, enabled) {
      const body: McpServerSwitchDto = { enabled };
      return postJson<void>(server(ref, "/enabled"), body);
    },
    setMcpToolAllowed(ref, tool, allowed) {
      const body: McpToolSwitchDto = { tool, allowed };
      return postJson<void>(server(ref, "/tools"), body);
    },
    keepMcpServerSecret(ref, secret) {
      const body: McpSecretInputDto = secret;
      return postJson<void>(server(ref, "/secrets"), body);
    },
    async beginMcpSignIn(ref, request) {
      const body = toMcpSignInRequestDto(request);
      return mapMcpSignIn(await postJson<McpSignInDto>(server(ref, "/sign-in"), body));
    },
    async getMcpSignIn(ref) {
      return mapMcpSignIn(await getJson<McpSignInDto>(server(ref, "/sign-in")));
    },
    finishMcpSignIn(ref, address) {
      const body: McpSignInLandingDto = { address };
      return postJson<void>(server(ref, "/sign-in/landing"), body);
    },
    cancelMcpSignIn: (ref) => deleteJson(server(ref, "/sign-in")),
    signOutMcpServer: (ref) => deleteJson(server(ref, "/session")),
    async getMcpKnowledgeExposure(projectId) {
      return mapMcpKnowledgeExposure(await getJson<McpKnowledgeExposureDto>(exposure(projectId)));
    },
    async setMcpKnowledgeExposure(projectId, value) {
      const body = toMcpKnowledgeExposureDto(value);
      return mapMcpKnowledgeExposure(
        await postJson<McpKnowledgeExposureDto>(exposure(projectId), body),
      );
    },
  };
}
