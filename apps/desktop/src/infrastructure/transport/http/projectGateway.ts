import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectGitPolicy } from "@/domain/project/projectGitPolicy";
import { readOrchDesktopApi } from "@/infrastructure/desktop/orchDesktopApi";
import type {
  CloneGitHubProjectResultDto,
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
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
  mapProject,
  mapProjectAnalysis,
  mapProjectGitPolicyToWire,
  mapProjectInitResult,
} from "@/infrastructure/transport/mappers/projectMapper";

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
    async listProjectsHub() {
      const rows = await getJson<ProjectHubEntryDtoWire[]>(apiUrl("/api/v3/projects/hub", baseUrl));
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
      const desktop = readOrchDesktopApi();
      if (!desktop) {
        return null;
      }
      return desktop.pickDirectory();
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
    async activateProject(id) {
      const dto = await postJson<ProjectDto>(
        apiUrl(`/api/projects/${encodeURIComponent(id)}/activate`, baseUrl),
        {},
      );
      return mapProject(dto);
    },
    async toggleProjectFavorite(id, favorite) {
      const dto = await patchJson<ProjectDto>(
        apiUrl(`/api/projects/${encodeURIComponent(id)}/favorite`, baseUrl),
        { favorite: favorite ?? null },
      );
      return mapProject(dto);
    },
    async updateProjectGitPolicy(projectId, policy) {
      const dto = await putJson<{
        default_remote: string;
        default_base_branch: string;
        card_base_branches: Array<{ card_type: string; base_branch: string }>;
        branch_prefix?: string | null;
      }>(
        apiUrl(`/api/v3/projects/${encodeURIComponent(projectId)}/git-policy`, baseUrl),
        mapProjectGitPolicyToWire(policy),
      );
      return {
        defaultRemote: dto.default_remote,
        defaultBaseBranch: dto.default_base_branch,
        cardBaseBranches: dto.card_base_branches.map((rule) => ({
          cardType: rule.card_type,
          baseBranch: rule.base_branch,
        })),
        branchPrefix: dto.branch_prefix ?? undefined,
      } satisfies ProjectGitPolicy;
    },
    async cloneGitHubProject(input) {
      const dto = await postJson<CloneGitHubProjectResultDto>(
        apiUrl("/api/v3/projects/clone", baseUrl),
        {
          repo: input.repo,
          destination_dir: input.destinationDir,
          display_name: input.displayName ?? null,
          initialize_orch: input.initializeOrch ?? false,
        },
      );
      return mapCloneGitHubProjectResult(dto);
    },
  };
}
