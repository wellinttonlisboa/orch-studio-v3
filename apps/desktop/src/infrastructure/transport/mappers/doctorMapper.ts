import type { DoctorReport } from "@/domain/doctor/doctorReport";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";
import type {
  DoctorReportDto,
  ProjectAnalysisDto,
  ProjectInitResultDto,
} from "@/infrastructure/generated/bindings";
import { mapProject } from "@/infrastructure/transport/mappers/projectMapper";

export function mapDoctorReport(dto: DoctorReportDto): DoctorReport {
  return {
    projectId: dto.project_id ?? undefined,
    overallStatus: dto.overall_status,
    passCount: dto.pass_count,
    warnCount: dto.warn_count,
    failCount: dto.fail_count,
    checks: dto.checks.map((check) => ({
      id: check.id,
      category: check.category,
      severity: check.severity,
      titleKey: check.title_key,
      detail: check.detail ?? undefined,
      remediationKey: check.remediation_key ?? undefined,
    })),
    checkedAtEpochMs: dto.checked_at_epoch_ms ?? 0,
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
