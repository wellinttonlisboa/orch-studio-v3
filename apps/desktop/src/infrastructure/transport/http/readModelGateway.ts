import type { ReadModelGateway } from "@/application/ports/readModelGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  ReadModelStatusDto,
  WorkspaceSearchHitDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapReadModelStatus,
  mapWorkspaceSearchHit,
} from "@/infrastructure/transport/mappers/readModelMapper";

export function createHttpReadModelGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ReadModelGateway {
  return {
    kind,
    async getStatus() {
      const dto = await getJson<ReadModelStatusDto>(apiUrl("/api/index/status", baseUrl));
      return mapReadModelStatus(dto);
    },
    async rebuild(projectId) {
      const dto = await postJson<ReadModelStatusDto>(apiUrl("/api/index/rebuild", baseUrl), {
        project_id: projectId ?? null,
      });
      return mapReadModelStatus(dto);
    },
    async searchWorkspace({ query, projectId, limit }) {
      const params = new URLSearchParams({ q: query });
      if (projectId) params.set("project_id", projectId);
      if (limit != null) params.set("limit", String(limit));
      const dto = await getJson<WorkspaceSearchHitDto[]>(
        apiUrl(`/api/search?${params.toString()}`, baseUrl),
      );
      return dto.map(mapWorkspaceSearchHit);
    },
  };
}
