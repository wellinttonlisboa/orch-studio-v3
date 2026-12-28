import type { GitChoices, GitSettings } from "@/domain/project/gitSettings";
import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";
import type { Project, ProjectHealthStatus } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import type { ProjectIcon } from "@/domain/project/projectIcon";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";
import type {
  CloneGitHubProjectResultDto,
  GitChoicesDto,
  GitSettingsDto,
  NewProjectDefaultsDto,
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
} from "@/infrastructure/generated/bindings";

function mapHealth(raw: string): ProjectHealthStatus {
  return raw === "ready" ? "ready" : "needs_setup";
}

export function mapProject(dto: ProjectDto): Project {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
    favorite: dto.favorite ?? false,
    lastOpenedAt: dto.last_opened_at ?? undefined,
    stackTags: dto.stack_tags ?? [],
    healthStatus: mapHealth(dto.health_status ?? "needs_setup"),
    icon: (dto.icon as ProjectIcon | null | undefined) ?? null,
    archivedAtUnixMs: dto.archived_at_unix_ms ?? null,
  };
}

type ProjectAnalysisDtoWire = ProjectAnalysisDto & {
  local_branches?: string[];
  remote_branches?: string[];
  suggested_default_base_branch?: string | null;
};

export function mapProjectAnalysis(dto: ProjectAnalysisDto): ProjectAnalysis {
  const wire = dto as ProjectAnalysisDtoWire;
  return {
    rootPath: dto.root_path,
    directoryExists: dto.directory_exists,
    isGitRepo: dto.is_git_repo,
    gitBranch: dto.git_branch ?? undefined,
    hasProjectFolder: dto.has_project_folder,
    hasAgentsMd: dto.has_agents_md,
    detectedStacks: dto.detected_stacks.map((stack) => ({
      id: stack.id,
      label: stack.label,
      markerFile: stack.marker_file,
    })),
    detectedAgentsCount: dto.detected_agents_count,
    localBranches: wire.local_branches ?? [],
    remoteBranches: wire.remote_branches ?? [],
    suggestedDefaultBaseBranch: wire.suggested_default_base_branch ?? undefined,
  };
}

export function mapGitSettings(dto: GitSettingsDto): GitSettings {
  const { own, in_effect: policy } = dto;
  return {
    own: {
      remote: own.remote ?? null,
      baseBranch: own.base_branch ?? null,
      branchPrefix: own.branch_prefix ?? null,
      branchNaming: own.branch_naming ?? null,
    },
    inEffect: policy
      ? {
          remote: policy.default_remote,
          baseBranch: policy.default_base_branch,
          branchPrefix: policy.branch_prefix ?? null,
          branchNaming: policy.branch_naming ?? null,
        }
      : null,
    exampleBranch: dto.example_branch ?? null,
  };
}

export function toGitChoicesDto(own: GitChoices): GitChoicesDto {
  return {
    remote: own.remote,
    base_branch: own.baseBranch,
    branch_prefix: own.branchPrefix,
    branch_naming: own.branchNaming,
  };
}

export function mapProjectInitResult(dto: ProjectInitResultDto): ProjectInitResult {
  return {
    project: mapProject(dto.project),
    createdFiles: dto.created_files,
    skippedFiles: dto.skipped_files,
    gitInitialized: dto.git_initialized,
  };
}

export function mapNewProjectDefaults(dto: NewProjectDefaultsDto): NewProjectDefaults {
  return { prepareAfterClone: dto.prepare_after_clone, createRepository: dto.create_repository };
}

export function mapCloneGitHubProjectResult(dto: CloneGitHubProjectResultDto): ProjectCloneResult {
  return {
    project: mapProject(dto.project),
    initResult: dto.init_result ? mapProjectInitResult(dto.init_result) : undefined,
  };
}
