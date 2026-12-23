import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapProjectAnalysis,
  mapProjectInitResult,
} from "@/infrastructure/transport/mappers/doctorMapper";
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
    async analyzeProject(path) {
      const dto = await postJson<ProjectAnalysisDto>(apiUrl("/api/v3/projects/analyze", baseUrl), {
        path,
      });
      return mapProjectAnalysis(dto);
    },
    async initializeProject(path, options) {
      const dto = await postJson<ProjectInitResultDto>(apiUrl("/api/v3/projects/init", baseUrl), {
        path,
        display_name: options?.displayName ?? null,
        init_git: options?.initGit ?? false,
      });
      return mapProjectInitResult(dto);
    },
  };
}
