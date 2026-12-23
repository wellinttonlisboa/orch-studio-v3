import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapProject } from "@/infrastructure/transport/mappers/projectMapper";

export function createHttpProjectGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectGateway {
  return {
    kind,
    async listProjects() {
      const projects = await getJson<ProjectDto[]>(apiUrl("/api/projects", baseUrl));
      return projects.map(mapProject);
    },
    async registerProject(path, displayName) {
      const dto = await postJson<ProjectDto>(apiUrl("/api/projects", baseUrl), {
        path,
        display_name: displayName ?? null,
      });
      return mapProject(dto);
    },
    async removeProject(id) {
      await deleteJson(apiUrl(`/api/projects/${encodeURIComponent(id)}`, baseUrl));
    },
    async pickProjectDirectory() {
      return null;
    },
  };
}
