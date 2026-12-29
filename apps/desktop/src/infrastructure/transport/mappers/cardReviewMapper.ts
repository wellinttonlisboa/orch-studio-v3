import type {
  AutoFixLoop,
  CardReviewReport,
  FileLayerDiff,
  ReviewFinding,
  TestLevelResult,
} from "@/domain/board/cardReview";
import type { CardReviewReportDto } from "@/infrastructure/generated/bindings";

export function mapCardReviewReport(dto: CardReviewReportDto): CardReviewReport {
  return {
    verdict: dto.verdict as CardReviewReport["verdict"],
    verdictNotes: dto.verdict_notes,
    findings: dto.findings.map(mapFinding),
    testResults: dto.test_results.map(mapTestLevel),
    codeReviewed: dto.code_reviewed,
    codeReviewSummary: dto.code_review_summary,
    fileDiffs: dto.file_diffs.map(mapFileDiff),
    autoFix: mapAutoFix(dto.auto_fix),
    testsCollected: dto.tests_collected,
    scanCollected: dto.scan_collected,
    verdictApproved: dto.verdict_approved,
    hasReviewMarkdown: dto.has_review_markdown,
    testPassRate: dto.test_pass_rate == null ? 0 : dto.test_pass_rate,
    openBlockers: dto.open_blockers,
    openMajors: dto.open_majors,
  };
}

function mapFinding(row: CardReviewReportDto["findings"][number]): ReviewFinding {
  return {
    id: row.id,
    severity: row.severity as ReviewFinding["severity"],
    message: row.message,
    filePath: row.file_path ?? undefined,
    line: row.line ?? undefined,
    explanation: row.explanation,
    suggestion: row.suggestion,
    reference: row.reference,
    resolved: row.resolved,
    dismissal: row.dismissal ?? undefined,
  };
}

function mapTestLevel(row: CardReviewReportDto["test_results"][number]): TestLevelResult {
  return {
    level: row.level as TestLevelResult["level"],
    passed: row.passed,
    failed: row.failed,
    skipped: row.skipped,
    outputExcerpt: row.output_excerpt,
  };
}

function mapFileDiff(row: CardReviewReportDto["file_diffs"][number]): FileLayerDiff {
  return {
    path: row.path,
    layer: row.layer as FileLayerDiff["layer"],
    additions: row.additions,
    deletions: row.deletions,
    diffExcerpt: row.diff_excerpt,
  };
}

function mapAutoFix(row: CardReviewReportDto["auto_fix"]): AutoFixLoop {
  return {
    iteration: row.iteration,
    maxIterations: row.max_iterations,
    lastTriggerReason: row.last_trigger_reason ?? undefined,
  };
}
