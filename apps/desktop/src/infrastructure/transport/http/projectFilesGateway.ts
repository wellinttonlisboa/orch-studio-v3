import type { ProjectFilesGateway } from "@/application/ports/projectFilesGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  ProjectFileEntryDto,
  ProjectFilePreviewDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapProjectFileEntry,
  mapProjectFilePreview,
} from "@/infrastructure/transport/mappers/projectFilesMapper";

function projectFilesPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/files${suffix}`, baseUrl);
}

export function createHttpProjectFilesGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectFilesGateway {
  return {
    kind,
    async listProjectFiles(projectId, options = {}) {
      const params = new URLSearchParams();
      if (options.rootRelative) {
        params.set("root_relative", options.rootRelative);
      }
      if (options.search) {
        params.set("search", options.search);
      }
      const query = params.toString();
      const url = query
        ? `${projectFilesPath(projectId, baseUrl, "")}?${query}`
        : projectFilesPath(projectId, baseUrl, "");
      const dto = await getJson<ProjectFileEntryDto[]>(url);
      return dto.map(mapProjectFileEntry);
    },
    async findProjectFiles(projectId, words, sessionId) {
      const asked = new URLSearchParams(sessionId ? { words, session: sessionId } : { words });
      const url = `${projectFilesPath(projectId, baseUrl, "/found")}?${asked}`;
      return (await getJson<ProjectFileEntryDto[]>(url)).map(mapProjectFileEntry);
    },
    namesWithSecrets(names) {
      return postJson<string[]>(apiUrl("/api/file-names/with-secrets", baseUrl), names);
    },
    async readProjectFile(projectId, relativePath) {
      const dto = await postJson<ProjectFilePreviewDto>(
        projectFilesPath(projectId, baseUrl, "/read"),
        { relative_path: relativePath },
      );
      return mapProjectFilePreview(dto);
    },
  };
}
