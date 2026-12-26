import type { RagGateway } from "@/application/ports/ragGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  CreateStandaloneRagProjectInputDto,
  CreateStandaloneRagProjectResultDto,
  RagConfigDto,
  RagIndexStatusDto,
  RagSearchHitDto,
  RagStatusDto,
  UpdateRagConfigInputDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapRagConfig,
  mapRagIndexStatus,
  mapRagSearchHit,
  mapRagStatus,
  mapStandaloneRagResult,
  toUpdateRagConfigInput,
} from "@/infrastructure/transport/mappers/ragMapper";

export function createHttpRagGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): RagGateway {
  const projectBase = (id: string) =>
    apiUrl(`/api/projects/${encodeURIComponent(id)}/rag`, baseUrl);

  return {
    kind,
    async getRagStatus(projectId) {
      const dto = await getJson<RagStatusDto>(`${projectBase(projectId)}/status`);
      return mapRagStatus(dto);
    },
    async updateRagConfig(projectId, config) {
      const body: UpdateRagConfigInputDto = toUpdateRagConfigInput(config);
      const dto = await postJson<RagConfigDto>(`${projectBase(projectId)}/config`, body);
      return mapRagConfig(dto);
    },
    async reindexProjectRag(projectId) {
      const dto = await postJson<RagIndexStatusDto>(`${projectBase(projectId)}/reindex`, {});
      return mapRagIndexStatus(dto);
    },
    async searchProjectRag(projectId, query, limit) {
      const url = `${projectBase(projectId)}/search?q=${encodeURIComponent(query)}&limit=${limit}`;
      const hits = await getJson<RagSearchHitDto[]>(url);
      return hits.map(mapRagSearchHit);
    },
    async createStandaloneRagProject(input) {
      const body: CreateStandaloneRagProjectInputDto = {
        parent_path: input.parentPath,
        folder_name: input.folderName,
        display_name: input.displayName ?? null,
        init_git: input.initGit,
      };
      const dto = await postJson<CreateStandaloneRagProjectResultDto>(
        apiUrl("/api/workspaces/standalone-rag", baseUrl),
        body,
      );
      return mapStandaloneRagResult(dto);
    },
  };
}
