import type { Project } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";
import type {
  ProjectAnalysisDto,
  ProjectDto,
  ProjectInitResultDto,
} from "@/infrastructure/generated/bindings";

export function mapProject(dto: ProjectDto): Project {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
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
