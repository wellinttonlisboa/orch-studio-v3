import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";
import type {
  ArchiveProjectBody,
  CloneGitHubProjectResultDto,
  CustomizeProjectBody,
  GitSettingsDto,
  MoveProjectBody,
  NewProjectDefaultsDto,
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
  TrustProjectCommandBody,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  patchJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapProjectHubEntry,
  type ProjectHubEntryDtoWire,
} from "@/infrastructure/transport/mappers/projectHubMapper";
import {
  mapCloneGitHubProjectResult,
  mapGitSettings,
  mapNewProjectDefaults,
  mapProject,
  mapProjectAnalysis,
  mapProjectInitResult,
  toGitChoicesDto,
} from "@/infrastructure/transport/mappers/projectMapper";

export function createHttpProjectGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectGateway {
  const gitSettingsUrl = (projectId: string | null) => {
    const path =
      projectId === null
        ? "/api/git-settings"
        : `/api/projects/${encodeURIComponent(projectId)}/git-settings`;
    return apiUrl(path, baseUrl);
  };
  return {
    kind,
    async listProjects() {
      const projects = await getJson<ProjectDto[]>(apiUrl("/api/projects", baseUrl));
      return projects.map(mapProject);
    },
    async listProjectsHub() {
      const rows = await getJson<ProjectHubEntryDtoWire[]>(apiUrl("/api/hub", baseUrl));
      return rows.map(mapProjectHubEntry);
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
      const desktop = readDesktopApi();
      if (!desktop) {
        return null;
      }
      return desktop.pickDirectory();
    },
    async analyzeProject(path) {
      const dto = await postJson<ProjectAnalysisDto>(apiUrl("/api/workspaces/analyze", baseUrl), {
        path,
      });
      return mapProjectAnalysis(dto);
    },
    async initializeProject(path, displayName) {
      const dto = await postJson<ProjectInitResultDto>(apiUrl("/api/workspaces/init", baseUrl), {
        path,
        display_name: displayName ?? null,
      });
      return mapProjectInitResult(dto);
    },
    async getNewProjectDefaults() {
      const url = apiUrl("/api/workspaces/defaults", baseUrl);
      return mapNewProjectDefaults(await getJson<NewProjectDefaultsDto>(url));
    },
    async saveNewProjectDefaults({ prepareAfterClone, createRepository }) {
      const body: NewProjectDefaultsDto = {
        prepare_after_clone: prepareAfterClone,
        create_repository: createRepository,
      };
      const url = apiUrl("/api/workspaces/defaults", baseUrl);
      return mapNewProjectDefaults(await putJson<NewProjectDefaultsDto>(url, body));
    },
    async activateProject(id) {
      const dto = await postJson<ProjectDto>(
        apiUrl(`/api/projects/${encodeURIComponent(id)}/activate`, baseUrl),
        {},
      );
      return mapProject(dto);
    },
    async customizeProject(id, displayName, icon) {
      const body: CustomizeProjectBody = { display_name: displayName, icon };
      const url = apiUrl(`/api/projects/${encodeURIComponent(id)}/identity`, baseUrl);
      return mapProject(await putJson<ProjectDto>(url, body));
    },
    async moveProject(id, path) {
      const url = apiUrl(`/api/projects/${encodeURIComponent(id)}/folder`, baseUrl);
      return mapProject(await putJson<ProjectDto>(url, { path } satisfies MoveProjectBody));
    },
    async openProjectConfig(path) {
      await readDesktopApi()?.openProjectConfig(path);
    },
    async archiveProject(id, archived) {
      const body: ArchiveProjectBody = { archived };
      const url = apiUrl(`/api/projects/${encodeURIComponent(id)}/archived`, baseUrl);
      return mapProject(await putJson<ProjectDto>(url, body));
    },
    async toggleProjectFavorite(id, favorite) {
      const dto = await patchJson<ProjectDto>(
        apiUrl(`/api/projects/${encodeURIComponent(id)}/favorite`, baseUrl),
        { favorite: favorite ?? null },
      );
      return mapProject(dto);
    },
    async getGitSettings(projectId) {
      return mapGitSettings(await getJson<GitSettingsDto>(gitSettingsUrl(projectId)));
    },
    async saveGitSettings(projectId, choices) {
      const url = gitSettingsUrl(projectId);
      return mapGitSettings(await putJson<GitSettingsDto>(url, toGitChoicesDto(choices)));
    },
    async trustCommand(projectId, command) {
      const path = `/api/projects/${encodeURIComponent(projectId)}/trusted-commands`;
      await postJson<void>(apiUrl(path, baseUrl), { command } satisfies TrustProjectCommandBody);
    },
    async cloneGitHubProject(input) {
      const dto = await postJson<CloneGitHubProjectResultDto>(
        apiUrl("/api/workspaces/clone", baseUrl),
        {
          repo: input.repo,
          parent_dir: input.parentDir,
          display_name: input.displayName ?? null,
        },
      );
      return mapCloneGitHubProjectResult(dto);
    },
  };
}
