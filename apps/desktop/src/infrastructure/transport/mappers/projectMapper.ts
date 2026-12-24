import type { Project, ProjectHealthStatus, ProjectKind } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";
import type {
  CloneGitHubProjectResultDto,
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
} from "@/infrastructure/generated/bindings";

function mapKind(raw: string): ProjectKind {
  return raw === "standalone_rag" ? "standalone_rag" : "repository";
}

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
    kind: mapKind(dto.kind ?? "repository"),
    healthStatus: mapHealth(dto.health_status ?? "needs_setup"),
  };
}

export function mapProjectAnalysis(dto: ProjectAnalysisDto): ProjectAnalysis {
  return {
    rootPath: dto.root_path,
    directoryExists: dto.directory_exists,
    isGitRepo: dto.is_git_repo,
    gitBranch: dto.git_branch ?? undefined,
    hasOrchV3: dto.has_orch_v3,
    hasAgentsMd: dto.has_agents_md,
    detectedStacks: dto.detected_stacks.map((stack) => ({
      id: stack.id,
      label: stack.label,
      markerFile: stack.marker_file,
    })),
    detectedAgentsCount: dto.detected_agents_count,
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

export function mapCloneGitHubProjectResult(dto: CloneGitHubProjectResultDto): ProjectCloneResult {
  return {
    project: mapProject(dto.project),
    initResult: dto.init_result ? mapProjectInitResult(dto.init_result) : undefined,
  };
}
