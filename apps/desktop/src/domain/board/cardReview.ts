export type ReviewVerdict = "pending" | "approved" | "changes_requested";

export type ReviewFindingSeverity = "blocker" | "major" | "minor" | "nit";

export type ReviewFinding = {
  id: string;
  severity: ReviewFindingSeverity;
  message: string;
  filePath?: string;
  line?: number;
  /** Why it matters. */
  explanation: string;
  /** How to fix it. */
  suggestion: string;
  /** Requirement or area it is about. */
  reference: string;
  resolved: boolean;
  /** Why a person left it out of the verdict. */
  dismissal?: string;
};

export type TestLevel = "unit" | "integration" | "e2e";

export type TestLevelResult = {
  level: TestLevel;
  passed: number;
  failed: number;
  skipped: number;
  outputExcerpt: string;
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
  /** Whether an agent told what it found in the changes. */
  codeReviewed: boolean;
  /** Its conclusion or, when it did not tell its findings, what it said. */
  codeReviewSummary: string;
  fileDiffs: FileLayerDiff[];
  autoFix: AutoFixLoop;
  testsCollected: boolean;
  scanCollected: boolean;
  verdictApproved: boolean;
  hasReviewMarkdown: boolean;
  testPassRate: number;
  openBlockers: number;
  openMajors: number;
};

const SEVERITIES: readonly ReviewFindingSeverity[] = ["blocker", "major", "minor", "nit"];

/** Whether nothing goes to a release while the finding is open. */
export function blocksVerdict(finding: ReviewFinding): boolean {
  return !finding.resolved && (finding.severity === "blocker" || finding.severity === "major");
}

/** What is open first, by how serious it is; what a person left out goes to the end. */
export function findingsInOrder(findings: readonly ReviewFinding[]): ReviewFinding[] {
  const place = (own: ReviewFinding) =>
    SEVERITIES.indexOf(own.severity) + (own.resolved ? SEVERITIES.length : 0);
  return [...findings].sort((one, other) => place(one) - place(other));
}

/** Requirements are told by their id; an area of the code has a name in every language. */
const AREAS = ["errors", "security", "performance", "architecture", "tests"] as const;
export type ReviewArea = (typeof AREAS)[number];

export function reviewArea(reference: string): ReviewArea | null {
  return AREAS.find((own) => own === reference) ?? null;
}

/**
 * Another CLI to read what `author` wrote, when the one that would do it is the same. Nobody sees
 * well the mistakes of its own text.
 */
export function otherReviewer(
  reviewer: string | null,
  author: string | null,
  installed: readonly string[],
): string | null {
  if (!author || reviewer !== author) {
    return null;
  }
  return installed.find((own) => own !== author) ?? null;
}
