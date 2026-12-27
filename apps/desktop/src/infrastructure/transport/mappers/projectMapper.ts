import type { Project, ProjectHealthStatus, ProjectKind } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import type { ProjectGitPolicyInput } from "@/domain/project/projectGitPolicy";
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

export function mapProjectGitPolicyToWire(policy: ProjectGitPolicyInput) {
  return {
    default_remote: policy.defaultRemote,
    default_base_branch: policy.defaultBaseBranch,
    card_base_branches: policy.cardBaseBranches.map((rule) => ({
      card_type: rule.cardType,
      base_branch: rule.baseBranch,
    })),
    branch_prefix: policy.branchPrefix ?? null,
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
