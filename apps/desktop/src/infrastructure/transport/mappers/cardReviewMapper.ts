import type {
  AutoFixLoop,
  CardReviewReport,
  FileLayerDiff,
  ReviewFinding,
  TestLevelResult,
  TraceabilityRow,
} from "@/domain/board/cardReview";

export type CardReviewReportDto = {
  verdict: string;
  verdict_notes: string;
  findings: Array<{
    id: string;
    severity: string;
    message: string;
    file_path: string | null;
    line: number | null;
    resolved: boolean;
  }>;
  test_results: Array<{
    level: string;
    passed: number;
    failed: number;
    skipped: number;
    output_excerpt: string;
  }>;
  traceability: Array<{
    criterion_id: string;
    test_case_id: string | null;
    task_id: string | null;
    finding_id: string | null;
  }>;
  file_diffs: Array<{
    path: string;
    layer: string;
    additions: number;
    deletions: number;
    diff_excerpt: string;
  }>;
  auto_fix: {
    iteration: number;
    max_iterations: number;
    last_trigger_reason: string | null;
  };
  tests_collected: boolean;
  scan_collected: boolean;
  gate4_approved: boolean;
  has_review_markdown: boolean;
  test_pass_rate: number | null;
  open_blockers: number;
  open_majors: number;
};

export function mapCardReviewReport(dto: CardReviewReportDto): CardReviewReport {
  return {
    verdict: dto.verdict as CardReviewReport["verdict"],
    verdictNotes: dto.verdict_notes,
    findings: dto.findings.map(mapFinding),
    testResults: dto.test_results.map(mapTestLevel),
    traceability: dto.traceability.map(mapTraceability),
    fileDiffs: dto.file_diffs.map(mapFileDiff),
    autoFix: mapAutoFix(dto.auto_fix),
    testsCollected: dto.tests_collected,
    scanCollected: dto.scan_collected,
    gate4Approved: dto.gate4_approved,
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
    resolved: row.resolved,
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

function mapTraceability(row: CardReviewReportDto["traceability"][number]): TraceabilityRow {
  return {
    criterionId: row.criterion_id,
    testCaseId: row.test_case_id ?? undefined,
    taskId: row.task_id ?? undefined,
    findingId: row.finding_id ?? undefined,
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
