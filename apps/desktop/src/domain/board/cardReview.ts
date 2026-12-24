export type ReviewVerdict = "pending" | "approved" | "changes_requested";

export type ReviewFindingSeverity = "blocker" | "major" | "minor" | "nit";

export type ReviewFinding = {
  id: string;
  severity: ReviewFindingSeverity;
  message: string;
  filePath?: string;
  line?: number;
  resolved: boolean;
};

export type TestLevel = "unit" | "integration" | "e2e";

export type TestLevelResult = {
  level: TestLevel;
  passed: number;
  failed: number;
  skipped: number;
  outputExcerpt: string;
};

export type TraceabilityRow = {
  criterionId: string;
  testCaseId?: string;
  taskId?: string;
  findingId?: string;
};

export type ArchitecturalLayer =
  "domain" | "application" | "infrastructure" | "presentation" | "other";

export type FileLayerDiff = {
  path: string;
  layer: ArchitecturalLayer;
  additions: number;
  deletions: number;
  diffExcerpt: string;
};

export type AutoFixLoop = {
  iteration: number;
  maxIterations: number;
  lastTriggerReason?: string;
};

export type CardReviewReport = {
  verdict: ReviewVerdict;
  verdictNotes: string;
  findings: ReviewFinding[];
  testResults: TestLevelResult[];
  traceability: TraceabilityRow[];
  fileDiffs: FileLayerDiff[];
  autoFix: AutoFixLoop;
  testsCollected: boolean;
  scanCollected: boolean;
  gate4Approved: boolean;
  hasReviewMarkdown: boolean;
  testPassRate: number;
  openBlockers: number;
  openMajors: number;
};
