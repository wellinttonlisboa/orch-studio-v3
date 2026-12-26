import type {
  SpecAnalyzeFinding,
  SpecAnalyzeReport,
  SpecAnalyzeSeverity,
  SpecArtifactBody,
  SpecArtifactEntry,
  TasksMdSummary,
  ToggleSpecTaskResult,
} from "@/domain/specKit/specKit";
import type {
  SpecAnalyzeFindingDto,
  SpecAnalyzeReportDto,
  SpecArtifactBodyDto,
  SpecArtifactEntryDto,
  TasksMdSummaryDto,
  ToggleSpecTaskResponseDto,
} from "@/infrastructure/generated/bindings";

function mapSeverity(token: string): SpecAnalyzeSeverity {
  return token === "warning" ? "warning" : "error";
}

export function mapSpecArtifactEntry(dto: SpecArtifactEntryDto): SpecArtifactEntry {
  return {
    relativePath: dto.relative_path,
    sizeBytes: dto.size_bytes,
  };
}

export function mapSpecArtifactBody(dto: SpecArtifactBodyDto): SpecArtifactBody {
  return {
    relativePath: dto.relative_path,
    content: dto.content,
  };
}

export function toSpecArtifactBodyDto(body: SpecArtifactBody): SpecArtifactBodyDto {
  return {
    relative_path: body.relativePath,
    content: body.content,
  };
}

export function mapSpecAnalyzeFinding(dto: SpecAnalyzeFindingDto): SpecAnalyzeFinding {
  return {
    severity: mapSeverity(dto.severity),
    code: dto.code,
    message: dto.message,
  };
}

export function mapSpecAnalyzeReport(dto: SpecAnalyzeReportDto): SpecAnalyzeReport {
  return {
    passed: dto.passed,
    findings: dto.findings.map(mapSpecAnalyzeFinding),
    unresolvedClarifications: dto.unresolved_clarifications,
  };
}

export function mapTasksMdSummary(dto: TasksMdSummaryDto): TasksMdSummary {
  return {
    total: dto.total,
    completed: dto.completed,
  };
}

export function mapToggleSpecTaskResult(dto: ToggleSpecTaskResponseDto): ToggleSpecTaskResult {
  return {
    content: dto.content,
    summary: mapTasksMdSummary(dto.summary),
  };
}
