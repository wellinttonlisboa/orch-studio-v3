import type { GitGateway } from "@/application/ports/gitGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { GitStatusDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapGitStatus } from "@/infrastructure/transport/mappers/gitMapper";

function projectGitPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/git${suffix}`, baseUrl);
}

export function createHttpGitGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): GitGateway {
  return {
    kind,
    async getStatus(projectId) {
      const dto = await getJson<GitStatusDto>(projectGitPath(projectId, baseUrl, "/status"));
      return mapGitStatus(dto);
    },
    async stage(projectId, paths) {
      await postJson(projectGitPath(projectId, baseUrl, "/stage"), { paths });
    },
    async unstage(projectId, paths) {
      await postJson(projectGitPath(projectId, baseUrl, "/unstage"), { paths });
    },
    async commit(projectId, message) {
      await postJson(projectGitPath(projectId, baseUrl, "/commit"), { message });
    },
  };
}
